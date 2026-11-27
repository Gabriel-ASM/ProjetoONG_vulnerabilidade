use super::win::{self, Fonte, Fontes};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::SB_VERT;

#[derive(Clone, Copy)]
pub struct Borda(f32, i32);

impl Borda {
    pub const fn de(valor: i32) -> Self {
        Self(0.0, valor)
    }
    pub const fn ate(valor: i32) -> Self {
        Self(1.0, -valor)
    }
    pub const fn meio(valor: i32) -> Self {
        Self(0.5, valor)
    }

    pub fn posicao(self, largura: i32, dpi: u32) -> i32 {
        (largura as f32 * self.0).round() as i32 + win::escala(self.1, dpi)
    }
}

#[derive(Clone, Copy)]
pub struct Lugar {
    pub esq: Borda,
    pub dir: Borda,
    pub topo: i32,
    pub altura: i32,
}

impl Lugar {
    pub const fn novo(esq: Borda, dir: Borda, topo: i32, altura: i32) -> Self {
        Self {
            esq,
            dir,
            topo,
            altura,
        }
    }

    pub const fn largura_toda(topo: i32, altura: i32) -> Self {
        Self::novo(Borda::de(20), Borda::ate(20), topo, altura)
    }

    pub const fn esquerda(topo: i32, altura: i32) -> Self {
        Self::novo(Borda::de(20), Borda::meio(-5), topo, altura)
    }

    pub const fn direita(topo: i32, altura: i32) -> Self {
        Self::novo(Borda::meio(5), Borda::ate(20), topo, altura)
    }

    /// Coluna `i` de `n` colunas iguais, com margens de 20 e espaço de 10 entre elas.
    pub fn coluna(i: usize, n: usize, topo: i32, altura: i32) -> Self {
        let (i, n) = (i as i32, n as i32);
        Self::novo(
            Borda(i as f32 / n as f32, 20 - 30 * i / n),
            Borda((i + 1) as f32 / n as f32, (10 * n - 30 * i - 30) / n),
            topo,
            altura,
        )
    }
}

pub struct Controle {
    pub janela: HWND,
    pub lugar: Lugar,
    pub fonte: Fonte,
    pub menu: bool,
    pub lista: bool,
}

impl Controle {
    pub fn posicionar(&self, largura: i32, origem_y: i32, dpi: u32) {
        let x = self.lugar.esq.posicao(largura, dpi);
        let y = origem_y + win::escala(self.lugar.topo, dpi);
        let w = self.lugar.dir.posicao(largura, dpi) - x;
        let h = win::escala(
            if self.menu {
                self.lugar.altura + 220
            } else {
                self.lugar.altura
            },
            dpi,
        );
        win::posicionar(self.janela, x, y, w, h);
        if self.lista {
            win::dimensionar_lista(self.janela);
        }
    }
}

pub struct Painel {
    pub janela: HWND,
    pub controles: Vec<Controle>,
    dpi: u32,
    y: i32,
}

impl Painel {
    pub fn novo(pai: HWND) -> Self {
        Self {
            janela: win::criar_painel(pai),
            controles: Vec::new(),
            dpi: win::dpi(pai),
            y: 0,
        }
    }

    pub fn limpar(&mut self) {
        for controle in self.controles.drain(..) {
            win::apagar(controle.janela);
        }
        self.y = 0;
    }

    pub fn area(&mut self, area: RECT, dpi: u32, fontes: &mut Fontes) {
        self.dpi = dpi;
        win::posicionar(
            self.janela,
            area.left,
            area.top,
            area.right - area.left,
            area.bottom - area.top,
        );
        for controle in &self.controles {
            fontes.usar(controle.janela, dpi, controle.fonte);
        }
        self.rolar(self.y);
    }

    pub fn rolar(&mut self, pos: i32) {
        let conteudo = win::escala(
            self.controles
                .iter()
                .map(|c| c.lugar.topo + c.lugar.altura)
                .max()
                .unwrap_or(0)
                + 16,
            self.dpi,
        );
        let cliente = win::cliente(self.janela);
        self.y = win::scroll_configurar(self.janela, SB_VERT, conteudo, cliente.bottom, pos);
        let largura = win::cliente(self.janela).right;
        for controle in &self.controles {
            controle.posicionar(largura, -self.y, self.dpi);
        }
        win::redesenhar(self.janela);
    }

    pub fn rolar_evento(&mut self, mouse: bool, valor: usize) {
        let pos = if mouse {
            let delta = (valor >> 16) as i16 as i32;
            self.y - delta * win::escala(54, self.dpi) / 120
        } else {
            win::scroll_valor(self.janela, SB_VERT, valor, win::escala(34, self.dpi))
        };
        self.rolar(pos);
    }

    pub fn revelar(&mut self, janela: HWND) {
        if let Some(controle) = self
            .controles
            .iter()
            .find(|controle| controle.janela == janela)
        {
            let topo = win::escala(controle.lugar.topo - 7, self.dpi);
            let base = win::escala(controle.lugar.topo + controle.lugar.altura + 6, self.dpi);
            let altura = win::cliente(self.janela).bottom;
            if self.y > topo {
                self.rolar(topo);
            } else if self.y + altura < base {
                self.rolar((base - altura).min(topo));
            }
        }
    }
}
