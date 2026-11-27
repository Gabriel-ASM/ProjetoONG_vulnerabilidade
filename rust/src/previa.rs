use crate::dominio::Resultado;
use image::RgbaImage;
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Graphics::Imaging::BitmapEncoder;
use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};

pub fn renderizar_pagina(pdf: &[u8], indice: u32) -> Resultado<(u32, RgbaImage)> {
    let (total, dados) =
        renderizar(pdf, indice).map_err(|_| "Não foi possível renderizar a prévia do PDF.")?;
    let imagem = image::load_from_memory_with_format(&dados, image::ImageFormat::Png)
        .map_err(|_| "O Windows retornou uma imagem de prévia inválida.")?;
    Ok((total, imagem.into_rgba8()))
}

// Chamado em uma thread de trabalho MTA. O renderizador e os streams ficam em memória.
fn renderizar(pdf: &[u8], indice: u32) -> windows::core::Result<(u32, Vec<u8>)> {
    let _apartamento = Apartamento::iniciar()?;
    let entrada = InMemoryRandomAccessStream::new()?;
    let escritor = DataWriter::CreateDataWriter(&entrada.GetOutputStreamAt(0)?)?;
    escritor.WriteBytes(pdf)?;
    escritor.StoreAsync()?.join()?;
    escritor.DetachStream()?;
    let documento = PdfDocument::LoadFromStreamAsync(&entrada)?.join()?;
    let total = documento.PageCount()?;
    let pagina = documento.GetPage(indice)?;
    let saida = InMemoryRandomAccessStream::new()?;
    let opcoes = PdfPageRenderOptions::new()?;
    opcoes.SetDestinationWidth(1280)?;
    opcoes.SetBitmapEncoderId(BitmapEncoder::PngEncoderId()?)?;
    pagina
        .RenderWithOptionsToStreamAsync(&saida, &opcoes)?
        .join()?;
    let tamanho = saida.Size()? as u32;
    let leitor = DataReader::CreateDataReader(&saida.GetInputStreamAt(0)?)?;
    let lidos = leitor.LoadAsync(tamanho)?.join()?;
    let mut bytes = vec![0; lidos as usize];
    leitor.ReadBytes(&mut bytes)?;
    Ok((total, bytes))
}

struct Apartamento;

impl Apartamento {
    fn iniciar() -> windows::core::Result<Self> {
        // SAFETY: inicialização balanceada por Drop, na mesma thread.
        unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
        Ok(Self)
    }
}

impl Drop for Apartamento {
    fn drop(&mut self) {
        // SAFETY: executado na thread que inicializou o apartamento.
        unsafe { RoUninitialize() };
    }
}
