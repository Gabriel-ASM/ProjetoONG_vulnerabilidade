use crate::dominio::{Campo, Candidato, Resultado, caixa};
use calamine::{DataRef, ExcelDateTime, Reader, Xlsx};
use rusqlite::{Connection, OpenFlags, types::ValueRef};
use rust_xlsxwriter::{Color, Format, FormatAlign, Workbook};
use std::collections::HashSet;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use tempfile::{Builder, NamedTempFile};
use uuid::Uuid;

const ABA: &str = "Pessoas";
const INVALIDA: &str = "Planilha inválida ou danificada. Em Dados e cópias de segurança, escolha uma cópia válida para restaurar.";
const LEITURA: &str =
    "Não foi possível ler a planilha. Feche-a no Excel e confira as permissões da pasta.";
const GRAVACAO: &str = "Não foi possível gravar. Feche a planilha no Excel, confira as permissões da pasta e tente novamente.";
const RESTAURAR: &str =
    "Não foi possível restaurar a cópia. Confira os arquivos e feche a planilha no Excel.";

pub fn pasta_dados() -> PathBuf {
    if let Some(pasta) = env::var_os("ONG_DADOS").filter(|valor| !valor.is_empty()) {
        return pasta.into();
    }
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(std::env::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("CurriculoSolidario")
}

pub struct Repositorio {
    pub caminho: PathBuf,
    pub aviso_backup: Option<PathBuf>,
}

impl Default for Repositorio {
    fn default() -> Self {
        Self::novo(pasta_dados().join("candidatos.xlsx"))
    }
}

impl Repositorio {
    pub fn novo(caminho: PathBuf) -> Self {
        Self {
            caminho,
            aviso_backup: None,
        }
    }

    pub fn caminho_backup(&self) -> PathBuf {
        self.caminho.with_extension("backup.xlsx")
    }

    fn bloqueio(&self) -> Resultado<File> {
        fs::create_dir_all(pasta_pai(&self.caminho)).map_err(|_| GRAVACAO)?;
        let arquivo = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.caminho.with_extension("lock"))
            .map_err(|_| GRAVACAO)?;
        arquivo
            .try_lock()
            .map_err(|_| "Outro atendimento está salvando. Tente novamente.")?;
        Ok(arquivo)
    }

    pub fn listar(&self, busca: &str) -> Resultado<Vec<Candidato>> {
        let busca = caixa(busca);
        let mut encontrados: Vec<_> = ler(&self.caminho, true)?
            .into_iter()
            .filter_map(|pessoa| {
                let chave = caixa(&pessoa.nome);
                chave.contains(&busca).then_some((chave, pessoa))
            })
            .collect();
        encontrados.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(encontrados.into_iter().map(|(_, pessoa)| pessoa).collect())
    }

    pub fn salvar(
        &mut self,
        pessoa: &mut Candidato,
        original: Option<&Candidato>,
    ) -> Resultado<()> {
        let _bloqueio = self.bloqueio()?;
        self.aviso_backup = None;
        let mut pessoas = self.listar("")?;
        let mut nova = pessoa.clone();
        if pessoa.id.is_empty() {
            nova.validar()?;
            nova.id = Uuid::new_v4().to_string();
        } else {
            let indice = conferir_versao(&pessoas, &pessoa.id, original)?;
            nova.validar_atualizacao(Some(&pessoas[indice]))?;
            if original == Some(pessoa) {
                return Ok(());
            }
            pessoas.remove(indice);
        }
        pessoas.push(nova);
        self.gravar(&pessoas)?;
        pessoa.id.clone_from(&pessoas.last().unwrap().id);
        Ok(())
    }

    pub fn excluir(&mut self, id: &str, original: Option<&Candidato>) -> Resultado<()> {
        let _bloqueio = self.bloqueio()?;
        let mut pessoas = self.listar("")?;
        let indice = conferir_versao(&pessoas, id, original)?;
        pessoas.remove(indice);
        self.gravar(&pessoas)
    }

    pub fn copiar(&self, destino: &Path) -> Resultado<()> {
        let _bloqueio = self.bloqueio()?;
        if mesmo_caminho(destino, &self.caminho) || mesmo_caminho(destino, &self.caminho_backup()) {
            return Err("Escolha outro arquivo para guardar a cópia de segurança.".into());
        }
        ler(&self.caminho, false)?;
        copiar_atomicamente(&self.caminho, destino).map_err(|_| {
            "Não foi possível salvar a cópia. Confira as permissões do destino.".into()
        })
    }

    pub fn restaurar(&self, origem: &Path) -> Resultado<Option<PathBuf>> {
        let _bloqueio = self.bloqueio()?;
        if mesmo_caminho(origem, &self.caminho) {
            return Err("Selecione uma cópia diferente da planilha atual.".into());
        }
        let pasta = pasta_pai(&self.caminho);
        let mut nova = temporario(pasta, ".restaurando-", ".xlsx").map_err(|_| RESTAURAR)?;
        copiar_para(origem, &mut nova).map_err(|_| RESTAURAR)?;
        ler(nova.path(), false)?;
        let anterior = self
            .preparar_anterior("antes-da-restauracao")
            .map_err(|_| RESTAURAR)?;
        nova.persist(&self.caminho).map_err(|_| RESTAURAR)?;
        Ok(anterior.map(CopiaAnterior::preservar))
    }

    pub fn importar_sqlite(&mut self, origem: &Path) -> Resultado<usize> {
        let _bloqueio = self.bloqueio()?;
        if !self.listar("")?.is_empty() {
            return Err("Importe a base antiga antes de criar novos cadastros.".into());
        }
        let pessoas = ler_sqlite(origem).map_err(
            |_| "Não foi possível ler os cadastros. Selecione uma base SQLite da versão antiga.",
        )?;
        let invalidos = pessoas
            .iter()
            .filter(|pessoa| pessoa.validar_legado().is_err())
            .count();
        if invalidos != 0 {
            return Err(format!(
                "{invalidos} cadastro(s) precisam de correção na base antiga. Confira nome, e-mail e tamanho dos campos antes de importar novamente."
            ));
        }
        if !pessoas.is_empty() {
            self.gravar(&pessoas)?;
        }
        Ok(pessoas.len())
    }

    fn preparar_anterior(&self, motivo: &str) -> io::Result<Option<CopiaAnterior>> {
        let mut origem = match File::open(&self.caminho) {
            Ok(arquivo) => arquivo,
            Err(erro) if erro.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(erro) => return Err(erro),
        };
        let nome = self
            .caminho
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        let prefixo = format!("{nome}-{motivo}-");
        let mut copia = temporario(pasta_pai(&self.caminho), &prefixo, ".xlsx")?;
        io::copy(&mut origem, &mut copia)?;
        copia.as_file().sync_all()?;
        Ok(Some(CopiaAnterior(copia)))
    }

    fn gravar(&mut self, pessoas: &[Candidato]) -> Resultado<()> {
        self.aviso_backup = None;
        let pasta = pasta_pai(&self.caminho);
        let mut novo = temporario(pasta, ".cadastros-", ".xlsx").map_err(|_| GRAVACAO)?;
        escrever_planilha(novo.as_file_mut(), pessoas).map_err(|_| GRAVACAO)?;
        novo.as_file().sync_all().map_err(|_| GRAVACAO)?;
        let anterior = self
            .preparar_anterior("recuperacao")
            .map_err(|_| GRAVACAO)?;
        novo.persist(&self.caminho).map_err(|_| GRAVACAO)?;
        if let Some(CopiaAnterior(anterior)) = anterior
            && let Err(erro) = anterior.persist(self.caminho_backup())
        {
            self.aviso_backup = Some(CopiaAnterior(erro.file).preservar());
        }
        Ok(())
    }
}

struct CopiaAnterior(NamedTempFile);

impl CopiaAnterior {
    fn preservar(self) -> PathBuf {
        // O arquivo já existe. Desarmar a remoção preserva a cópia mesmo após fechar o aplicativo.
        let (arquivo, mut caminho) = self.0.into_parts();
        drop(arquivo);
        caminho.disable_cleanup(true);
        caminho
            .keep()
            .unwrap_or_else(|erro| erro.path.to_path_buf())
    }
}

pub(crate) fn pasta_pai(caminho: &Path) -> &Path {
    caminho
        .parent()
        .filter(|pasta| !pasta.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn temporario(pasta: &Path, prefixo: &str, sufixo: &str) -> io::Result<NamedTempFile> {
    Builder::new()
        .prefix(prefixo)
        .suffix(sufixo)
        .tempfile_in(pasta)
}

fn mesmo_caminho(a: &Path, b: &Path) -> bool {
    a == b || (fs::canonicalize(a).ok().zip(fs::canonicalize(b).ok())).is_some_and(|(a, b)| a == b)
}

fn copiar_para(origem: &Path, destino: &mut NamedTempFile) -> io::Result<()> {
    io::copy(&mut File::open(origem)?, destino)?;
    destino.as_file().sync_all()
}

fn copiar_atomicamente(origem: &Path, destino: &Path) -> io::Result<()> {
    let mut copia = temporario(pasta_pai(destino), ".backup-", ".xlsx")?;
    copiar_para(origem, &mut copia)?;
    copia.persist(destino).map_err(|erro| erro.error)?;
    Ok(())
}

fn conferir_versao(
    pessoas: &[Candidato],
    id: &str,
    original: Option<&Candidato>,
) -> Resultado<usize> {
    let indice = pessoas
        .iter()
        .position(|pessoa| pessoa.id == id)
        .ok_or("Este cadastro foi excluído. Volte à busca para consultar a lista atual.")?;
    if original.is_some_and(|anterior| *anterior != pessoas[indice]) {
        return Err("Este cadastro foi alterado em outra janela. A versão salva foi preservada. Consulte a versão atual antes de editar novamente.".into());
    }
    Ok(indice)
}

fn ler(caminho: &Path, aceitar_ausente: bool) -> Resultado<Vec<Candidato>> {
    let arquivo = match File::open(caminho) {
        Ok(arquivo) => arquivo,
        Err(erro) if erro.kind() == io::ErrorKind::NotFound => {
            return if aceitar_ausente {
                Ok(Vec::new())
            } else {
                Err("A cópia selecionada não foi encontrada.".into())
            };
        }
        Err(_) => return Err(LEITURA.into()),
    };
    let mut planilha = Xlsx::new(BufReader::new(arquivo)).map_err(|_| INVALIDA)?;
    let mut celulas = planilha.worksheet_cells_reader(ABA).map_err(|_| INVALIDA)?;
    let mut titulos = Vec::new();
    let mut linha_atual = 0;
    let mut candidato = Candidato::default();
    let mut pessoas = Vec::new();
    let mut ids = HashSet::new();
    let mut tem_dados = false;

    while let Some(celula) = celulas
        .next_cell_with_formula_metadata()
        .map_err(|_| INVALIDA)?
    {
        let (linha, coluna) = celula.pos;
        if celula.formula.is_some() || linha < linha_atual {
            return Err(INVALIDA.into());
        }
        if linha != linha_atual {
            if tem_dados {
                adicionar_pessoa(&mut pessoas, &mut ids, std::mem::take(&mut candidato))?;
            }
            linha_atual = linha;
            tem_dados = false;
        }
        if matches!(celula.value, DataRef::Empty) {
            continue;
        }
        let &campo = Campo::TODOS.get(coluna as usize).ok_or(INVALIDA)?;
        let valor = texto_celula(celula.value);
        if linha == 0 {
            if titulos.len() != coluna as usize || valor != campo.coluna() {
                return Err(INVALIDA.into());
            }
            titulos.push(campo);
        } else {
            candidato.definir(campo, valor);
            tem_dados = true;
        }
    }
    if titulos != Campo::TODOS {
        return Err(INVALIDA.into());
    }
    if tem_dados {
        adicionar_pessoa(&mut pessoas, &mut ids, candidato)?;
    }
    Ok(pessoas)
}

fn adicionar_pessoa(
    pessoas: &mut Vec<Candidato>,
    ids: &mut HashSet<String>,
    pessoa: Candidato,
) -> Resultado<()> {
    if pessoa.id.is_empty() || !ids.insert(pessoa.id.clone()) {
        return Err(INVALIDA.into());
    }
    pessoas.push(pessoa);
    Ok(())
}

fn texto_celula(valor: DataRef<'_>) -> String {
    match valor {
        DataRef::Int(n) => n.to_string(),
        DataRef::Float(n) => n.to_string(),
        DataRef::String(s) | DataRef::DurationIso(s) => s,
        DataRef::DateTimeIso(s) => s.replace('T', " "),
        DataRef::SharedString(s) => s.to_owned(),
        DataRef::Bool(true) => "True".into(),
        DataRef::Bool(false) => "False".into(),
        DataRef::DateTime(d) => texto_data(d),
        DataRef::Error(e) => e.to_string(),
        DataRef::Empty => String::new(),
    }
}

fn texto_data(data: ExcelDateTime) -> String {
    const MS_DIA: i64 = 86_400_000;
    let serial = data.as_f64();
    let millis = (serial * MS_DIA as f64).round_ties_even() as i64;
    let horario = |h, m, s, ms: i64, hora_com_zero| {
        let hora = if hora_com_zero {
            format!("{h:02}")
        } else {
            format!("{h}")
        };
        let mut valor = format!("{hora}:{m:02}:{s:02}");
        if ms != 0 {
            valor.push_str(&format!(".{ms:03}000"));
        }
        valor
    };
    if data.is_duration() {
        let dias = millis.div_euclid(MS_DIA);
        let ms = millis.rem_euclid(MS_DIA);
        let hora = horario(
            ms / 3_600_000,
            ms / 60_000 % 60,
            ms / 1000 % 60,
            ms % 1000,
            false,
        );
        return match dias {
            0 => hora,
            1 | -1 => format!("{dias} day, {hora}"),
            _ => format!("{dias} days, {hora}"),
        };
    }
    let (ano, mes, dia, h, m, s, ms) = data.to_ymd_hms_milli();
    let hora = horario(
        i64::from(h),
        i64::from(m),
        i64::from(s),
        i64::from(ms),
        true,
    );
    if (0.0..1.0).contains(&serial) && millis < MS_DIA {
        return hora;
    }
    // O leitor legado usa o calendário gregoriano também para o dia fictício do Excel.
    let dia = if (ano, mes, dia) == (1900, 2, 29) {
        28
    } else {
        dia
    };
    format!("{ano:04}-{mes:02}-{dia:02} {hora}")
}

fn escrever_planilha(
    arquivo: &mut File,
    pessoas: &[Candidato],
) -> Result<(), rust_xlsxwriter::XlsxError> {
    let mut livro = Workbook::new();
    let aba = livro.add_worksheet();
    aba.set_name(ABA)?;
    let cabecalho = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(0x164E63);
    let texto = Format::new()
        .set_num_format("@")
        .set_align(FormatAlign::Top)
        .set_text_wrap();
    for (coluna, &campo) in Campo::TODOS.iter().enumerate() {
        aba.write_string_with_format(0, coluna as u16, campo.coluna(), &cabecalho)?;
        aba.set_column_width(coluna as u16, 28)?;
    }
    for (linha, pessoa) in (1..).zip(pessoas) {
        for (coluna, &campo) in Campo::TODOS.iter().enumerate() {
            aba.write_string_with_format(linha, coluna as u16, pessoa.ler(campo), &texto)?;
        }
    }
    aba.set_freeze_panes(1, 1)?;
    aba.autofilter(0, 0, pessoas.len() as u32, Campo::TODOS.len() as u16 - 1)?;
    livro.save_to_writer(arquivo)
}

fn ler_sqlite(origem: &Path) -> rusqlite::Result<Vec<Candidato>> {
    let banco = Connection::open_with_flags(origem, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut consulta = banco.prepare("SELECT * FROM candidatos")?;
    let mapeamento = [
        ("nome_completo", Campo::Nome),
        ("telefone", Campo::Telefone),
        ("email", Campo::Email),
        ("formacao_academica", Campo::Formacao),
        ("cursos", Campo::Cursos),
        ("competencias", Campo::Competencias),
        ("experiencias_profissionais", Campo::Experiencias),
    ];
    let colunas: Vec<_> = mapeamento
        .into_iter()
        .filter_map(|(nome, campo)| {
            consulta
                .column_index(nome)
                .ok()
                .map(|indice| (campo, indice))
        })
        .collect();
    consulta
        .query_map([], |linha| {
            let mut pessoa = Candidato {
                id: Uuid::new_v4().to_string(),
                ..Candidato::default()
            };
            for &(campo, indice) in &colunas {
                let valor = match linha.get_ref(indice)? {
                    ValueRef::Null | ValueRef::Integer(0) | ValueRef::Real(0.0) => String::new(),
                    ValueRef::Integer(n) => n.to_string(),
                    ValueRef::Real(n) => format!("{n:?}"),
                    ValueRef::Text(texto) => String::from_utf8_lossy(texto).into_owned(),
                    ValueRef::Blob(blob) => format!("{blob:?}"),
                };
                pessoa.definir(campo, valor);
            }
            Ok(pessoa)
        })?
        .collect()
}
