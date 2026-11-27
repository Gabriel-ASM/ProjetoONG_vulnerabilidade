mod metricas;

use crate::banco::pasta_pai;
use crate::dominio::{Campo, Candidato, Resultado, SECOES, linhas};
use crate::experiencias::ler_experiencias;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Rgb, RgbImage};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use std::fs;
use std::io::Write;
use std::path::Path;
use tempfile::NamedTempFile;
use unicode_normalization::UnicodeNormalization;

const MM: f32 = 72.0 / 25.4;
const LARGURA: f32 = 210.0 * MM;
const ALTURA: f32 = 297.0 * MM;
const MARGEM_X: f32 = 19.0 * MM + 6.0;
const MARGEM_Y: f32 = 18.0 * MM + 6.0;
const LARGURA_UTIL: f32 = LARGURA - 2.0 * MARGEM_X;
const RETRATO: Name = Name(b"Foto");
const FONTES: [Name; 4] = [
    Name(b"Normal"),
    Name(b"Negrito"),
    Name(b"Simbolo"),
    Name(b"Ornamento"),
];
const LARGURAS: [[u16; 256]; 4] = [
    metricas::NORMAL,
    metricas::NEGRITO,
    metricas::SIMBOLO,
    metricas::ORNAMENTO,
];
const CP1252: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Modelo {
    #[default]
    Classico,
    Estilizado,
    ComFoto,
}

impl Modelo {
    pub const TODOS: [Self; 3] = [Self::Classico, Self::Estilizado, Self::ComFoto];

    pub fn nome(self) -> &'static str {
        match self {
            Self::Classico => "Clássico",
            Self::Estilizado => "Estilizado",
            Self::ComFoto => "Com foto",
        }
    }
}

const FOTO_LARGURA: u32 = 450;
const FOTO_ALTURA: u32 = 600;

pub fn preparar_foto(origem: &Path) -> Resultado<Vec<u8>> {
    const INVALIDA: &str = "Não foi possível abrir a foto. Escolha uma imagem JPG ou PNG válida.";
    let leitor = ImageReader::open(origem)
        .and_then(ImageReader::with_guessed_format)
        .map_err(|_| INVALIDA)?;
    if !matches!(leitor.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
        return Err(INVALIDA.into());
    }
    let mut decodificador = leitor.into_decoder().map_err(|_| INVALIDA)?;
    let (largura, altura) = decodificador.dimensions();
    if u64::from(largura) * u64::from(altura) > 25_000_000 {
        return Err("Escolha uma foto JPG ou PNG de até 25 megapixels.".into());
    }
    if largura == 0 || altura == 0 {
        return Err(INVALIDA.into());
    }
    let orientacao = decodificador.orientation().map_err(|_| INVALIDA)?;
    let mut imagem = DynamicImage::from_decoder(decodificador).map_err(|_| INVALIDA)?;
    imagem.apply_orientation(orientacao);
    let branca = if imagem.color().has_alpha() {
        let rgba = imagem.into_rgba8();
        RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
            let [r, g, b, a] = rgba.get_pixel(x, y).0;
            let alfa = u32::from(a);
            Rgb([r, g, b]
                .map(|canal| ((u32::from(canal) * alfa + 255 * (255 - alfa) + 127) / 255) as u8))
        })
    } else {
        imagem.into_rgb8()
    };
    let retrato = DynamicImage::ImageRgb8(branca).resize_to_fill(
        FOTO_LARGURA,
        FOTO_ALTURA,
        image::imageops::FilterType::CatmullRom,
    );
    let mut dados = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut dados, 90)
        .encode_image(&retrato)
        .map_err(|_| INVALIDA)?;
    Ok(dados)
}

type Cor = (u8, u8, u8);
const TEXTO: Cor = (38, 52, 58);
const DETALHE: Cor = (56, 73, 82);
const DIVISAO: Cor = (183, 198, 202);

#[derive(Clone, Copy)]
struct Estilo {
    tamanho: f32,
    entrelinha: f32,
    cor: Cor,
    negrito: bool,
    centro: bool,
}

impl Estilo {
    fn regular(tamanho: f32, entrelinha: f32) -> Self {
        Self {
            tamanho,
            entrelinha,
            cor: TEXTO,
            negrito: false,
            centro: false,
        }
    }
}

#[derive(Clone, Copy)]
struct Glifo {
    fonte: u8,
    codigo: u8,
}

impl Glifo {
    fn de(letra: char, negrito: bool) -> Self {
        let normal = |codigo| Self {
            fonte: u8::from(negrito),
            codigo,
        };
        match letra {
            ' '..='~' | '\u{a0}'..='\u{ff}' => normal(letra as u8),
            _ => {
                if let Some(i) = CP1252.chars().position(|l| l == letra && !l.is_control()) {
                    return normal(0x80 + i as u8);
                }
                if let Ok(i) = metricas::SIMBOLOS.binary_search_by_key(&letra, |&(c, _, _)| c) {
                    let (_, fonte, codigo) = metricas::SIMBOLOS[i];
                    return Self { fonte, codigo };
                }
                // Mantém o mesmo sinal de glifo ausente das fontes padrão usadas no legado.
                Self {
                    fonte: 3,
                    codigo: b'n',
                }
            }
        }
    }

    fn medida(self) -> f32 {
        f32::from(LARGURAS[usize::from(self.fonte)][usize::from(self.codigo)])
    }
}

fn quebrar(texto: &str, largura: f32, estilo: Estilo) -> Vec<Vec<Glifo>> {
    let limite = largura * 1000.0 / estilo.tamanho;
    let espaco = Glifo::de(' ', estilo.negrito);
    let mut resultado = Vec::new();
    let mut linha = Vec::new();
    let mut medida = 0.0;
    for palavra in texto.split_whitespace() {
        let glifos: Vec<_> = palavra
            .nfc()
            .map(|l| Glifo::de(l, estilo.negrito))
            .collect();
        let medida_palavra = glifos.iter().map(|glifo| glifo.medida()).sum::<f32>();
        if !linha.is_empty() {
            if medida + espaco.medida() + medida_palavra <= limite {
                linha.push(espaco);
                medida += espaco.medida();
            } else {
                resultado.push(std::mem::take(&mut linha));
                medida = 0.0;
            }
        }
        for glifo in glifos {
            if !linha.is_empty() && medida + glifo.medida() > limite {
                resultado.push(std::mem::take(&mut linha));
                medida = 0.0;
            }
            medida += glifo.medida();
            linha.push(glifo);
        }
    }
    if !linha.is_empty() {
        resultado.push(linha);
    }
    resultado
}

fn pintar(conteudo: &mut Content, (r, g, b): Cor) {
    conteudo.set_fill_rgb(
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
    );
}

fn escrever_linha(
    conteudo: &mut Content,
    linha: &[Glifo],
    x: f32,
    y: f32,
    largura: f32,
    estilo: Estilo,
) {
    let deslocamento = if estilo.centro {
        let medida =
            linha.iter().map(|glifo| glifo.medida()).sum::<f32>() * estilo.tamanho / 1000.0;
        (largura - medida) / 2.0
    } else {
        0.0
    };
    pintar(conteudo, estilo.cor);
    conteudo.begin_text();
    conteudo.next_line(x + deslocamento, ALTURA - y - estilo.tamanho);
    for grupo in linha.chunk_by(|a, b| a.fonte == b.fonte) {
        let bytes: Vec<_> = grupo.iter().map(|glifo| glifo.codigo).collect();
        conteudo.set_font(FONTES[usize::from(grupo[0].fonte)], estilo.tamanho);
        conteudo.show(Str(&bytes));
    }
    conteudo.end_text();
}

struct Pagina {
    conteudo: Content,
    retrato: bool,
}

impl Default for Pagina {
    fn default() -> Self {
        Self {
            conteudo: Content::new(),
            retrato: false,
        }
    }
}

struct Fluxo {
    paginas: Vec<Pagina>,
    pagina: Pagina,
    y: f32,
    retrato: Option<(f32, f32)>,
}

impl Fluxo {
    fn novo() -> Self {
        Self {
            paginas: Vec::new(),
            pagina: Pagina::default(),
            y: MARGEM_Y,
            retrato: None,
        }
    }

    fn reservar(&mut self, altura: f32) {
        if self.y + altura > ALTURA - MARGEM_Y && self.y > MARGEM_Y {
            self.paginas.push(std::mem::take(&mut self.pagina));
            self.y = MARGEM_Y;
            self.retrato = None;
        }
    }

    fn espaco(&mut self, altura: f32) {
        self.y += altura;
    }

    fn retangulo(&mut self, x: f32, y: f32, largura: f32, altura: f32, cor: Cor) {
        pintar(&mut self.pagina.conteudo, cor);
        self.pagina
            .conteudo
            .rect(x, ALTURA - y - altura, largura, altura)
            .fill_nonzero();
    }

    fn divisoria(&mut self, cor: Cor, altura: f32) {
        self.retangulo(MARGEM_X, self.y, LARGURA_UTIL, altura, cor);
        self.y += altura;
    }

    fn foto(&mut self, x: f32) {
        let largura = 22.5 * MM;
        let altura = 30.0 * MM;
        self.pagina
            .conteudo
            .save_state()
            .transform([largura, 0.0, 0.0, altura, x, ALTURA - self.y - altura])
            .x_object(RETRATO)
            .restore_state();
        self.pagina.retrato = true;
        self.retrato = Some((largura + 12.0, self.y + altura));
    }

    fn identidade(&mut self, texto: &str, estilo: Estilo, padding: f32) {
        let recuo = self
            .retrato
            .filter(|&(_, base)| self.y < base)
            .map_or(0.0, |(recuo, _)| recuo);
        self.paragrafo(texto, estilo, padding + recuo, padding, false);
    }

    fn paragrafo(
        &mut self,
        texto: &str,
        estilo: Estilo,
        esquerda: f32,
        direita: f32,
        marcador: bool,
    ) {
        let largura = LARGURA_UTIL - esquerda - direita;
        let x = MARGEM_X + esquerda;
        for (i, linha) in quebrar(texto, largura, estilo).into_iter().enumerate() {
            self.reservar(estilo.entrelinha);
            if i == 0 && marcador {
                let glifo = Glifo::de('•', false);
                escrever_linha(
                    &mut self.pagina.conteudo,
                    &[glifo],
                    x - 12.0,
                    self.y,
                    largura,
                    estilo,
                );
            }
            escrever_linha(
                &mut self.pagina.conteudo,
                &linha,
                x,
                self.y,
                largura,
                estilo,
            );
            self.espaco(estilo.entrelinha);
        }
    }

    fn perfil(&mut self, texto: &str, estilo: Estilo, fundo: Cor, padding: f32) {
        let largura = LARGURA_UTIL - 28.0;
        let linhas = quebrar(texto, largura, estilo);
        let mut restantes = linhas.as_slice();
        while !restantes.is_empty() {
            self.reservar(estilo.entrelinha + 2.0 * padding);
            let livres = ALTURA - MARGEM_Y - self.y - 2.0 * padding;
            let quantidade = (livres / estilo.entrelinha).floor().max(1.0) as usize;
            let (trecho, resto) = restantes.split_at(quantidade.min(restantes.len()));
            let altura = trecho.len() as f32 * estilo.entrelinha + 2.0 * padding;
            self.retangulo(MARGEM_X, self.y, LARGURA_UTIL, altura, fundo);
            self.espaco(padding);
            for linha in trecho {
                escrever_linha(
                    &mut self.pagina.conteudo,
                    linha,
                    MARGEM_X + 14.0,
                    self.y,
                    largura,
                    estilo,
                );
                self.espaco(estilo.entrelinha);
            }
            self.espaco(padding);
            restantes = resto;
        }
    }

    fn terminar(mut self) -> Vec<Pagina> {
        self.paginas.push(self.pagina);
        self.paginas
    }
}

pub fn curriculo_em_memoria(
    pessoa: &Candidato,
    modelo: Modelo,
    foto: Option<&[u8]>,
) -> Resultado<Vec<u8>> {
    pessoa.validar_legado()?;
    let foto = if modelo == Modelo::ComFoto {
        Some(
            foto.filter(|foto| !foto.is_empty())
                .ok_or("Selecione uma foto para usar o modelo Com foto.")?,
        )
    } else {
        None
    };
    let perfil = pessoa.perfil_profissional();
    let secoes: Vec<_> = SECOES
        .iter()
        .filter_map(|&(campo, titulo)| {
            let valor = if campo == Campo::Objetivo {
                &perfil
            } else {
                pessoa.ler(campo)
            }
            .trim();
            (!valor.is_empty()).then_some((campo, titulo, valor))
        })
        .collect();
    let curto = secoes.len() <= 4
        && secoes
            .iter()
            .map(|(_, _, valor)| valor.chars().count())
            .sum::<usize>()
            <= 480;
    let classico = modelo == Modelo::Classico;
    let destaque = if classico { (35, 60, 74) } else { (21, 84, 81) };
    let fundo = if classico {
        (239, 244, 246)
    } else {
        (236, 244, 240)
    };
    let corpo = if curto {
        Estilo::regular(12.5, 19.0)
    } else {
        Estilo::regular(11.0, 14.0)
    };
    let nome = Estilo {
        negrito: true,
        centro: classico,
        cor: destaque,
        tamanho: if curto { 34.0 } else { 27.0 },
        entrelinha: if curto { 40.0 } else { 33.0 },
    };
    let contato = Estilo {
        centro: classico,
        ..if curto {
            Estilo::regular(11.5, 16.0)
        } else {
            Estilo::regular(10.5, 15.0)
        }
    };
    let secao = Estilo {
        negrito: true,
        cor: destaque,
        ..Estilo::regular(if curto { 12.0 } else { 11.0 }, corpo.entrelinha)
    };
    let mut fluxo = Fluxo::novo();
    fluxo.divisoria(destaque, if classico { 2.0 } else { 3.0 });
    fluxo.espaco(if curto { 9.0 * MM } else { 5.0 * MM });

    let contatos = [&pessoa.cidade, &pessoa.telefone, &pessoa.email]
        .into_iter()
        .filter(|valor| !valor.is_empty())
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" | ");
    let referencia = if pessoa.contato_referencia.is_empty() {
        String::new()
    } else {
        format!("Referência: {}", pessoa.contato_referencia)
    };
    let cartao = curto
        && [&pessoa.nome, &contatos, &referencia]
            .into_iter()
            .map(|s| s.chars().count())
            .sum::<usize>()
            <= 272;
    let padding = if cartao { 15.0 } else { 0.0 };
    if cartao {
        let largura = LARGURA_UTIL
            - 2.0 * padding
            - if foto.is_some() {
                22.5 * MM + 12.0
            } else {
                0.0
            };
        let altura = quebrar(&pessoa.nome, largura, nome).len() as f32 * nome.entrelinha
            + 9.0
            + (quebrar(&contatos, largura, contato).len()
                + quebrar(&referencia, largura, contato).len()) as f32
                * contato.entrelinha;
        fluxo.retangulo(
            MARGEM_X,
            fluxo.y,
            LARGURA_UTIL,
            altura.max(if foto.is_some() { 30.0 * MM } else { 0.0 }) + 42.0,
            fundo,
        );
        fluxo.espaco(21.0);
    }
    if foto.is_some() {
        fluxo.foto(MARGEM_X + padding);
    }
    fluxo.identidade(&pessoa.nome, nome, padding);
    fluxo.espaco(9.0);
    fluxo.identidade(&contatos, contato, padding);
    fluxo.identidade(&referencia, contato, padding);
    if let Some((_, base)) = fluxo.retrato.take() {
        fluxo.y = fluxo.y.max(base);
    }
    if cartao {
        fluxo.espaco(21.0);
    }
    fluxo.espaco(if curto { 7.0 * MM } else { 4.0 * MM });
    for (campo, titulo, valor) in secoes {
        let inicio = if curto { 23.0 } else { 10.0 };
        let apos_titulo = if campo == Campo::Objetivo {
            if curto { 37.0 } else { 22.0 }
        } else if modelo == Modelo::Estilizado {
            14.0
        } else {
            6.5
        };
        fluxo.reservar(inicio + secao.entrelinha + apos_titulo + corpo.entrelinha);
        fluxo.espaco(inicio);
        let titulo = titulo.to_uppercase();
        if campo == Campo::Objetivo {
            fluxo.paragrafo(&titulo, secao, 0.0, 0.0, false);
            fluxo.espaco(if curto { 9.0 } else { 6.0 });
            fluxo.perfil(valor, corpo, fundo, if curto { 14.0 } else { 8.0 });
            fluxo.espaco(if curto { 11.0 } else { 5.0 });
            continue;
        }
        if modelo == Modelo::Estilizado {
            fluxo.retangulo(
                MARGEM_X,
                fluxo.y,
                LARGURA_UTIL,
                secao.entrelinha + 6.0,
                fundo,
            );
            fluxo.espaco(3.0);
            fluxo.paragrafo(&titulo, secao, 7.0, 7.0, false);
            fluxo.espaco(11.0);
        } else {
            fluxo.paragrafo(&titulo, secao, 0.0, 0.0, false);
            fluxo.divisoria(DIVISAO, 0.5);
            fluxo.espaco(6.0);
        }
        if campo == Campo::Experiencias {
            montar_experiencias(&mut fluxo, valor, corpo);
        } else {
            let marcador = matches!(campo, Campo::Competencias | Campo::Cursos | Campo::Idiomas);
            for linha in linhas(valor).filter(|linha| !linha.trim().is_empty()) {
                fluxo.paragrafo(
                    linha,
                    corpo,
                    if marcador { 12.0 } else { 0.0 },
                    0.0,
                    marcador,
                );
                fluxo.espaco(5.0);
            }
        }
    }
    Ok(escrever_pdf(fluxo.terminar(), foto))
}

fn montar_experiencias(fluxo: &mut Fluxo, valor: &str, corpo: Estilo) {
    for (indice, experiencia) in ler_experiencias(valor).enumerate() {
        if indice != 0 {
            fluxo.espaco(8.0);
        }
        if !experiencia.atividade.is_empty() {
            let titulo = [experiencia.atividade, &experiencia.organizacao]
                .into_iter()
                .filter(|dado| !dado.is_empty())
                .collect::<Vec<_>>()
                .join(" | ");
            let detalhe = [experiencia.contexto, &experiencia.periodo]
                .into_iter()
                .filter(|dado| !dado.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            fluxo.reservar(
                corpo.entrelinha
                    + if detalhe.is_empty() { 0.0 } else { 17.0 }
                    + if experiencia.linhas.is_empty() {
                        0.0
                    } else {
                        corpo.entrelinha
                    },
            );
            fluxo.paragrafo(
                &titulo,
                Estilo {
                    negrito: true,
                    ..corpo
                },
                0.0,
                0.0,
                false,
            );
            fluxo.espaco(2.0);
            if !detalhe.is_empty() {
                let estilo = Estilo {
                    cor: DETALHE,
                    ..Estilo::regular(10.0, 13.0)
                };
                fluxo.paragrafo(&detalhe, estilo, 0.0, 0.0, false);
                fluxo.espaco(4.0);
            }
        }
        for linha in experiencia.linhas {
            if let Some(tarefa) = linha
                .strip_prefix("- ")
                .or_else(|| linha.strip_prefix("• "))
            {
                fluxo.paragrafo(tarefa, corpo, 12.0, 0.0, true);
                fluxo.espaco(3.0);
            } else {
                fluxo.paragrafo(linha, corpo, 0.0, 0.0, false);
                fluxo.espaco(5.0);
            }
        }
    }
}

fn escrever_pdf(paginas: Vec<Pagina>, foto: Option<&[u8]>) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let raiz = Ref::new(2);
    let fontes = [Ref::new(4), Ref::new(5), Ref::new(6), Ref::new(7)];
    let imagem = Ref::new(8);
    let ids: Vec<_> = (0..paginas.len() as i32)
        .map(|i| Ref::new(9 + 2 * i))
        .collect();
    pdf.catalog(Ref::new(1)).pages(raiz);
    pdf.pages(raiz)
        .kids(ids.iter().copied())
        .count(ids.len() as i32);
    pdf.document_info(Ref::new(3)).title(TextStr("Currículo"));
    pdf.type1_font(fontes[0])
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(fontes[1])
        .base_font(Name(b"Helvetica-Bold"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(fontes[2]).base_font(Name(b"Symbol"));
    pdf.type1_font(fontes[3]).base_font(Name(b"ZapfDingbats"));
    if let Some(foto) = foto {
        let mut objeto = pdf.image_xobject(imagem, foto);
        objeto.filter(Filter::DctDecode);
        objeto
            .width(FOTO_LARGURA as i32)
            .height(FOTO_ALTURA as i32)
            .bits_per_component(8);
        objeto.color_space().device_rgb();
    }
    for (pagina, id) in paginas.into_iter().zip(ids) {
        let conteudo = Ref::new(id.get() + 1);
        let mut atual = pdf.page(id);
        atual
            .parent(raiz)
            .media_box(Rect::new(0.0, 0.0, LARGURA, ALTURA))
            .contents(conteudo);
        let mut recursos = atual.resources();
        {
            let mut lista = recursos.fonts();
            for (nome, fonte) in FONTES.into_iter().zip(fontes) {
                lista.pair(nome, fonte);
            }
        }
        if pagina.retrato {
            recursos.x_objects().pair(RETRATO, imagem);
        }
        recursos.finish();
        atual.finish();
        pdf.stream(conteudo, &pagina.conteudo.finish());
    }
    pdf.finish()
}

pub fn gerar_curriculo(
    pessoa: &Candidato,
    destino: &Path,
    modelo: Modelo,
    foto: Option<&[u8]>,
) -> Resultado<()> {
    const ERRO: &str =
        "Não foi possível salvar o PDF. Confira a pasta e feche o arquivo se estiver aberto.";
    let pdf = curriculo_em_memoria(pessoa, modelo, foto)?;
    let pasta = pasta_pai(destino);
    fs::create_dir_all(pasta).map_err(|_| ERRO)?;
    let mut temporario = NamedTempFile::new_in(pasta).map_err(|_| ERRO)?;
    temporario.write_all(&pdf).map_err(|_| ERRO)?;
    temporario.as_file().sync_all().map_err(|_| ERRO)?;
    temporario.persist(destino).map_err(|_| ERRO)?;
    Ok(())
}

pub fn nome_pdf(cargo: Option<&str>) -> String {
    let cargo = cargo
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c < ' ' || "<>:\"/\\|?*".contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect::<String>();
    let cargo: String = cargo.trim_matches([' ', '.']).chars().take(80).collect();
    if cargo.is_empty() {
        "Curriculo.pdf".into()
    } else {
        format!("Curriculo - {cargo}.pdf")
    }
}
