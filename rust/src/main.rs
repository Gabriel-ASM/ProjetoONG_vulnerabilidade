#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod ui;

mod amostras;
mod pacote;

use curriculo_solidario::dominio::Resultado;
use std::path::PathBuf;
use std::process::ExitCode;

fn executar() -> Resultado<()> {
    let mut argumentos = std::env::args_os().skip(1);
    match argumentos.next().as_deref() {
        Some(opcao) if opcao == "--smoke-test" => pacote::verificar(),
        Some(opcao) if opcao == "--empacotar" => pacote::empacotar(),
        Some(opcao) if opcao == "--gerar-exemplos" => {
            let destino = argumentos
                .next()
                .map_or_else(|| PathBuf::from("output/pdf"), PathBuf::from);
            amostras::gerar(&destino)
        }
        Some(_) => {
            Err("Opção desconhecida. Use --smoke-test, --empacotar ou --gerar-exemplos.".into())
        }
        None => abrir_interface(),
    }
}

#[cfg(windows)]
fn abrir_interface() -> Resultado<()> {
    ui::executar()
}

#[cfg(not(windows))]
fn abrir_interface() -> Resultado<()> {
    Err("A interface está disponível no Windows.".into())
}

fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("{erro}");
            #[cfg(windows)]
            if std::env::args_os().len() == 1 {
                ui::mostrar_falha(&erro);
            }
            ExitCode::FAILURE
        }
    }
}
