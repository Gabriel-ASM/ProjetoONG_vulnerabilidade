use curriculo_solidario::banco::Repositorio;
use curriculo_solidario::curriculo::{Modelo, gerar_curriculo, preparar_foto};
use curriculo_solidario::dominio::{Candidato, Resultado};
use std::fs::{self, File};
use std::io::{self, Seek, Write};
use tempfile::NamedTempFile;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const PASTA: &str = "CurriculoSolidario";
const APLICATIVO: &str = "CurriculoSolidario.exe";
const GUIA: &str = include_str!("../../docs/LEIA-ME-Rust.txt");
const LICENCAS: &str = include_str!("../../docs/LICENCAS-Rust.txt");

pub fn empacotar() -> Resultado<()> {
    if !cfg!(windows) || cfg!(debug_assertions) {
        return Err("Para empacotar, compile a versão release para o Windows.".into());
    }
    let criar = || -> Result<(), Box<dyn std::error::Error>> {
        let exe = std::env::current_exe()?;
        let pt = std::path::Path::new("dist");
        fs::create_dir_all(pt)?;
        let arquitetura = match std::env::consts::ARCH {
            "x86_64" => "x64",
            "aarch64" => "arm64",
            nome => nome,
        };
        let saida = pt.join(format!("CurriculoSolidario-Windows-{arquitetura}.zip"));
        let mut temporario = NamedTempFile::new_in(pt)?;
        let mut arquivo = File::open(exe)?;
        {
            let mut zip = ZipWriter::new(temporario.as_file_mut());
            let opcoes = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(9));
            zip.start_file(format!("{PASTA}/{APLICATIVO}"), opcoes)?;
            io::copy(&mut arquivo, &mut zip)?;
            zip.start_file(format!("{PASTA}/LEIA-ME.txt"), opcoes)?;
            zip.write_all(GUIA.as_bytes())?;
            zip.start_file(format!("{PASTA}/LICENCAS.txt"), opcoes)?;
            zip.write_all(LICENCAS.as_bytes())?;
            zip.finish()?;
        }
        temporario.as_file_mut().rewind()?;
        let mut zip = ZipArchive::new(temporario.as_file_mut())?;
        for i in 0..zip.len() {
            io::copy(&mut zip.by_index(i)?, &mut io::sink())?;
        }
        drop(zip);
        temporario.as_file().sync_all()?;
        temporario.persist(&saida)?;
        println!("{}", saida.display());
        Ok(())
    };
    criar().map_err(|erro| format!("Não foi possível empacotar o aplicativo. {erro}"))
}

pub fn verificar() -> Resultado<()> {
    let raiz = tempfile::tempdir().map_err(|erro| erro.to_string())?;
    let mut repo = Repositorio::novo(raiz.path().join("candidatos.xlsx"));
    let mut pessoa = Candidato {
        nome: "Pessoa fictícia".into(),
        competencias: "Organização".into(),
        ..Candidato::default()
    };
    repo.salvar(&mut pessoa, None)?;
    let original = pessoa.clone();
    pessoa.nome = "Cadastro atualizado".into();
    repo.salvar(&mut pessoa, Some(&original))?;
    verificar_condicao(
        repo.listar("")? == [pessoa],
        "A planilha não guardou a edição.",
    )?;
    repo.restaurar(&repo.caminho_backup())?;
    verificar_condicao(
        repo.listar("")? == [original.clone()],
        "A restauração não recuperou o cadastro.",
    )?;

    let origem = raiz.path().join("antigo.db");
    {
        let banco = rusqlite::Connection::open(&origem).map_err(|erro| erro.to_string())?;
        banco.execute_batch("CREATE TABLE candidatos (nome_completo TEXT); INSERT INTO candidatos VALUES ('Pessoa antiga');")
            .map_err(|erro| erro.to_string())?;
    }
    let mut novo = Repositorio::novo(raiz.path().join("migracao.xlsx"));
    verificar_condicao(
        novo.importar_sqlite(&origem)? == 1,
        "A migração SQLite não leu o cadastro.",
    )?;

    let fotografia = image::RgbImage::from_pixel(160, 120, image::Rgb([21, 84, 81]));
    let mut retrato = None;
    for extensao in ["jpg", "png"] {
        let caminho = raiz.path().join(format!("retrato.{extensao}"));
        fotografia.save(&caminho).map_err(|erro| erro.to_string())?;
        let foto = preparar_foto(&caminho)?;
        let imagem = image::load_from_memory(&foto).map_err(|erro| erro.to_string())?;
        verificar_condicao(
            imagem.width() == 450 && imagem.height() == 600,
            "A foto ficou com tamanho incorreto.",
        )?;
        retrato = Some(foto);
    }
    let mut pessoa = original;
    pessoa.experiencias =
        "Tarefa fictícia longa para verificar a quebra de página no currículo gerado.\n".repeat(90);
    for modelo in Modelo::TODOS {
        let destino = raiz.path().join(format!("{}.pdf", modelo.nome()));
        gerar_curriculo(&pessoa, &destino, modelo, retrato.as_deref())?;
        let pdf = fs::read(destino).map_err(|erro| erro.to_string())?;
        verificar_condicao(pdf.starts_with(b"%PDF"), "O arquivo gerado não é um PDF.")?;
        #[cfg(windows)]
        {
            let (paginas, raster) = curriculo_solidario::previa::renderizar_pagina(&pdf, 1)?;
            verificar_condicao(
                paginas > 1 && raster.width() == 1280 && raster.height() > 1280,
                "A prévia não conseguiu rasterizar a segunda página A4.",
            )?;
        }
    }
    Ok(())
}

fn verificar_condicao(ok: bool, erro: &str) -> Resultado<()> {
    if ok { Ok(()) } else { Err(erro.into()) }
}
