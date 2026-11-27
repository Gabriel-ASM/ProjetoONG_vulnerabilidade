use super::win;
use curriculo_solidario::curriculo::{Modelo, curriculo_em_memoria};
use curriculo_solidario::dominio::{Candidato, Resultado};
use curriculo_solidario::previa::renderizar_pagina;
use std::collections::VecDeque;
use std::sync::{Arc, mpsc};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::HDC;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RIGHT, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SB_HORZ, SB_VERT, WM_HSCROLL, WM_KEYDOWN, WM_MOUSEWHEEL,
};

pub const ZOOMS: [&str; 4] = ["Página inteira", "Largura", "100%", "150%"];

#[derive(Default)]
pub struct Visualizador {
    pub pagina: u32,
    pub total: u32,
    pub zoom: usize,
    pub status: String,
    revisao: u64,
    pedido: Option<(u64, u32)>,
    fila: Option<Fila>,
    raster: Option<Arc<Raster>>,
    x: i32,
    y: i32,
}

struct Raster {
    dados: Vec<u8>,
    largura: i32,
    altura: i32,
}

struct Pedido {
    revisao: u64,
    pagina: u32,
    pessoa: Candidato,
    modelo: Modelo,
    foto: Option<Arc<[u8]>>,
}

enum Trabalho {
    Renderizar(Box<Pedido>),
    Limpar,
}

type Renderizada = (u32, Arc<Raster>);
type Resposta = (u64, u32, Resultado<Renderizada>);

struct Fila {
    enviar: mpsc::Sender<Trabalho>,
    receber: mpsc::Receiver<Resposta>,
}

fn iniciar_fila(janela: usize) -> std::io::Result<Fila> {
    let (enviar, entrada) = mpsc::channel();
    let (saida, receber) = mpsc::channel();
    std::thread::Builder::new()
        .name("previa-a4".into())
        .spawn(move || {
            let mut revisao_atual = None;
            let mut pdf = None;
            let mut paginas = VecDeque::<(u32, Renderizada)>::new();
            while let Ok(trabalho) = entrada.recv() {
                let Trabalho::Renderizar(pedido) = entrada.try_iter().last().unwrap_or(trabalho)
                else {
                    revisao_atual = None;
                    pdf = None;
                    paginas.clear();
                    continue;
                };
                if revisao_atual != Some(pedido.revisao) {
                    revisao_atual = Some(pedido.revisao);
                    pdf = Some(curriculo_em_memoria(
                        &pedido.pessoa,
                        pedido.modelo,
                        pedido.foto.as_deref(),
                    ));
                    paginas.clear();
                }
                let resposta = match paginas
                    .iter()
                    .position(|(numero, _)| *numero == pedido.pagina)
                {
                    Some(indice) => {
                        let (_, renderizada) = paginas.remove(indice).unwrap();
                        paginas.push_front((pedido.pagina, renderizada.clone()));
                        Ok(renderizada)
                    }
                    None => pdf
                        .as_ref()
                        .unwrap()
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|pdf| {
                            let (total, imagem) = renderizar_pagina(pdf, pedido.pagina)?;
                            let (largura, altura) = imagem.dimensions();
                            let mut dados = imagem.into_raw();
                            for pixel in dados.as_chunks_mut::<4>().0 {
                                pixel.swap(0, 2);
                            }
                            let raster = Arc::new(Raster {
                                dados,
                                largura: largura as i32,
                                altura: altura as i32,
                            });
                            paginas.push_front((pedido.pagina, (total, Arc::clone(&raster))));
                            paginas.truncate(3);
                            Ok((total, raster))
                        }),
                };
                if saida
                    .send((pedido.revisao, pedido.pagina, resposta))
                    .is_err()
                {
                    break;
                }
                win::notificar_preview(janela);
            }
        })?;
    Ok(Fila { enviar, receber })
}

impl Visualizador {
    pub fn reiniciar(&mut self) {
        if let Some(fila) = &self.fila {
            let _ = fila.enviar.send(Trabalho::Limpar);
        }
        self.revisao = self.revisao.wrapping_add(1);
        self.pagina = 0;
        self.total = 0;
        self.pedido = None;
        self.raster = None;
        self.status.clear();
        self.x = 0;
        self.y = 0;
    }

    pub fn precisa_solicitar(&self) -> bool {
        self.pedido != Some((self.revisao, self.pagina))
    }

    pub fn ir(&mut self, delta: i32) {
        let proxima = self.pagina.saturating_add_signed(delta);
        if proxima < self.total && proxima != self.pagina {
            self.pagina = proxima;
            self.raster = None;
            self.x = 0;
            self.y = 0;
        }
    }

    pub fn solicitar(
        &mut self,
        janela: HWND,
        pessoa: Candidato,
        modelo: Modelo,
        foto: Option<Arc<[u8]>>,
    ) {
        if modelo == Modelo::ComFoto && foto.is_none() {
            self.status = "Selecione uma foto para ver este modelo.".into();
            return;
        }
        if pessoa.nome.trim().is_empty() {
            self.status = "Informe o nome para ver o currículo.".into();
            return;
        }
        self.pedido = Some((self.revisao, self.pagina));
        self.status = "Montando a página do currículo…".into();
        if self.fila.is_none() {
            self.fila = iniciar_fila(janela as usize).ok();
        }
        let pedido = Pedido {
            revisao: self.revisao,
            pagina: self.pagina,
            pessoa,
            modelo,
            foto,
        };
        if !self.fila.as_ref().is_some_and(|fila| {
            fila.enviar
                .send(Trabalho::Renderizar(Box::new(pedido)))
                .is_ok()
        }) {
            self.fila = None;
            self.status = "A prévia está indisponível. Você ainda pode exportar o PDF.".into();
        }
    }

    pub fn tentar(&mut self) {
        self.pedido = None;
        self.status.clear();
    }

    pub fn receber(&mut self) {
        let Some(fila) = &self.fila else { return };
        for (revisao, pagina, resposta) in fila.receber.try_iter() {
            if (revisao, pagina) != (self.revisao, self.pagina) {
                continue;
            }
            match resposta {
                Ok((total, raster)) => {
                    self.total = total;
                    self.raster = Some(raster);
                    self.status.clear();
                }
                Err(erro) => self.status = erro,
            }
        }
    }

    fn tamanho(&self, janela: HWND) -> (i32, i32) {
        let Some(raster) = &self.raster else {
            return (0, 0);
        };
        let area = win::cliente(janela);
        let escala = match self.zoom {
            0 => ((area.right - 20) as f64 / f64::from(raster.largura))
                .min((area.bottom - 20) as f64 / f64::from(raster.altura)),
            1 => (area.right - 20) as f64 / f64::from(raster.largura),
            _ => {
                let a4 = win::escala(794, win::dpi(janela)) as f64;
                a4 / f64::from(raster.largura) * if self.zoom == 3 { 1.5 } else { 1.0 }
            }
        }
        .max(0.01);
        (
            (f64::from(raster.largura) * escala).round() as i32,
            (f64::from(raster.altura) * escala).round() as i32,
        )
    }

    pub fn barras(&mut self, janela: HWND) {
        // Uma barra pode mudar o espaço disponível para o encaixe da outra.
        let area = win::cliente(janela);
        let (w, h) = self.tamanho(janela);
        self.x = win::scroll_configurar(janela, SB_HORZ, w + 20, area.right, self.x);
        self.y = win::scroll_configurar(janela, SB_VERT, h + 20, area.bottom, self.y);
        let area = win::cliente(janela);
        let (w, h) = self.tamanho(janela);
        self.x = win::scroll_configurar(janela, SB_HORZ, w + 20, area.right, self.x);
        self.y = win::scroll_configurar(janela, SB_VERT, h + 20, area.bottom, self.y);
        win::redesenhar(janela);
    }

    pub fn rolar(&mut self, janela: HWND, mensagem: u32, valor: usize) {
        let passo = win::escala(48, win::dpi(janela));
        match mensagem {
            WM_MOUSEWHEEL => self.y -= ((valor >> 16) as i16 as i32) * passo / 120,
            WM_HSCROLL => self.x = win::scroll_valor(janela, SB_HORZ, valor, passo),
            WM_KEYDOWN => match valor as u16 {
                VK_UP => self.y -= passo,
                VK_DOWN => self.y += passo,
                VK_LEFT => self.x -= passo,
                VK_RIGHT => self.x += passo,
                VK_PRIOR => self.y -= win::cliente(janela).bottom,
                VK_NEXT => self.y += win::cliente(janela).bottom,
                VK_HOME => self.y = 0,
                VK_END => self.y = i32::MAX,
                _ => (),
            },
            _ => self.y = win::scroll_valor(janela, SB_VERT, valor, passo),
        }
        self.barras(janela);
    }

    pub fn desenhar(&self, janela: HWND, dc: HDC) {
        let Some(raster) = &self.raster else { return };
        let (largura, altura) = self.tamanho(janela);
        let area = win::cliente(janela);
        let x = ((area.right - largura) / 2).max(10) - self.x;
        let y = 10 - self.y;
        let destino = RECT {
            left: x,
            top: y,
            right: x + largura,
            bottom: y + altura,
        };
        win::desenhar_raster(dc, &raster.dados, (raster.largura, raster.altura), destino);
    }
}
