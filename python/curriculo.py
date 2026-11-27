"""Geração de PDF A4 sem navegador, LaTeX ou serviços externos."""
import os
import tempfile
from io import BytesIO
from pathlib import Path
from xml.sax.saxutils import escape
from PIL import Image as ImagemPIL, ImageOps
from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER, TA_LEFT
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.platypus import SimpleDocTemplate, Image, ImageAndFlowables, Paragraph, Spacer, HRFlowable, Table
from dominio import MODELOS_PDF
from experiencias import ler_experiencias


def preparar_foto(origem):
    """Normaliza a orientação e recorta a foto 3:4, sem incorporar seus metadados."""
    try:
        with ImagemPIL.open(origem, formats=("JPEG", "PNG")) as original:
            if original.width * original.height > 25_000_000:
                raise ValueError("Escolha uma foto JPG ou PNG de até 25 megapixels.")
            imagem = ImageOps.fit(ImageOps.exif_transpose(original).convert("RGBA"), (450, 600))
            fundo = ImagemPIL.new("RGB", imagem.size, "white")
            fundo.paste(imagem, mask=imagem.getchannel("A"))
            saida = BytesIO()
            fundo.save(saida, format="JPEG", quality=90)
            return saida.getvalue()
    except (OSError, ImagemPIL.DecompressionBombError) as exc:
        raise ValueError("Não foi possível abrir a foto. Escolha uma imagem JPG ou PNG válida.") from exc


def montar_experiencias(valor, normal):
    titulo = ParagraphStyle("Atividade", parent=normal, fontName="Helvetica-Bold",
                            spaceAfter=2, keepWithNext=True)
    detalhe = ParagraphStyle("Contexto", parent=normal, textColor=colors.HexColor("#384952"),
                             fontSize=10, leading=13, spaceAfter=4, keepWithNext=True)
    tarefa = ParagraphStyle("Tarefa", parent=normal, leftIndent=12, bulletIndent=1, spaceAfter=3)
    itens = []
    for experiencia in ler_experiencias(valor):
        if itens:
            itens.append(Spacer(1, 8))
        if experiencia.atividade:
            cabecalho = " | ".join(filter(None, (experiencia.atividade, experiencia.organizacao)))
            metadados = " · ".join(filter(None, (experiencia.contexto, experiencia.periodo)))
            estilo = titulo if metadados or experiencia.linhas else ParagraphStyle(
                "Atividade avulsa", parent=titulo, keepWithNext=False,
            )
            itens.append(Paragraph(escape(cabecalho), estilo))
            if metadados:
                estilo = detalhe if experiencia.linhas else ParagraphStyle(
                    "Contexto avulso", parent=detalhe, keepWithNext=False,
                )
                itens.append(Paragraph(escape(metadados), estilo))
        for linha in experiencia.linhas:
            if linha.startswith(("- ", "• ")):
                itens.append(Paragraph(escape(linha[2:].strip()), tarefa, bulletText="•"))
            else:
                itens.append(Paragraph(escape(linha), normal))
    return itens


def _montar_curriculo(pessoa, modelo, foto):
    pessoa.validar()
    if modelo not in MODELOS_PDF:
        raise ValueError("Escolha um modelo de currículo válido.")
    if modelo == "Com foto" and not foto:
        raise ValueError("Selecione uma foto para usar o modelo Com foto.")
    secoes = [(campo, rotulo, valor.strip()) for campo, rotulo, valor in pessoa.secoes_curriculo() if valor.strip()]
    curto = len(secoes) <= 4 and sum(len(valor) for _, _, valor in secoes) <= 480
    destaque = colors.HexColor("#233C4A" if modelo == "Clássico" else "#155451")
    cor_divisoria = colors.HexColor("#B7C6CA")
    cor_perfil = colors.HexColor("#EFF4F6" if modelo == "Clássico" else "#ECF4F0")
    alinhamento = TA_CENTER if modelo == "Clássico" else TA_LEFT
    normal = ParagraphStyle("Corpo", fontName="Helvetica", fontSize=12.5 if curto else 11,
                            leading=19 if curto else 15, spaceAfter=5, textColor=colors.HexColor("#26343A"))
    tamanho_nome = 34 if curto else 27
    titulo = ParagraphStyle("Nome", parent=normal, fontName="Helvetica-Bold", fontSize=tamanho_nome,
                            leading=tamanho_nome + 6, alignment=alinhamento, spaceAfter=9, textColor=destaque)
    contato = ParagraphStyle("Contato", parent=normal, alignment=alinhamento,
                              fontSize=11.5 if curto else 10.5, leading=16 if curto else 15)
    secao = ParagraphStyle("Secao", parent=normal, fontName="Helvetica-Bold", fontSize=12 if curto else 11,
                           spaceBefore=23 if curto else 12, spaceAfter=6, keepWithNext=True, textColor=destaque)
    perfil_titulo = ParagraphStyle("Título do perfil", parent=secao, spaceAfter=16 if curto else 10)
    perfil = ParagraphStyle("Perfil automático", parent=normal, leftIndent=14, rightIndent=14,
                            backColor=cor_perfil, borderPadding=(14 if curto else 8, 14, 14 if curto else 8, 14),
                            spaceAfter=25 if curto else 13)
    itens = [HRFlowable(width="100%", thickness=2 if modelo == "Clássico" else 3, color=destaque),
             Spacer(1, (9 if curto else 5) * mm)]
    if modelo == "Estilizado":
        secao.backColor = cor_perfil
        secao.borderPadding = (3, 7, 3, 7)
        secao.spaceAfter = 8
    identidade = [Paragraph(escape(pessoa.nome), titulo)]
    contatos = [pessoa.cidade, pessoa.telefone, pessoa.email]
    if any(contatos):
        identidade.append(Paragraph(escape(" | ".join(x for x in contatos if x)), contato))
    if pessoa.contato_referencia:
        identidade.append(Paragraph("<b>Referência:</b> " + escape(pessoa.contato_referencia), contato))
    retrato = Image(BytesIO(foto), width=22.5 * mm, height=30 * mm) if modelo == "Com foto" else None
    if curto and sum(map(len, (pessoa.nome, *contatos, pessoa.contato_referencia))) <= 260:
        colunas = [[retrato, identidade]] if retrato else [[identidade]]
        larguras = [32 * mm, None] if retrato else [None]
        itens.append(Table(colunas, colWidths=larguras, style=[
            ("BACKGROUND", (0, 0), (-1, -1), cor_perfil),
            ("VALIGN", (0, 0), (-1, -1), "MIDDLE"),
            ("TOPPADDING", (0, 0), (-1, -1), 21),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 21),
            ("LEFTPADDING", (0, 0), (-1, -1), 15),
            ("RIGHTPADDING", (0, 0), (-1, -1), 15),
        ]))
    elif retrato:
        itens.append(ImageAndFlowables(retrato, identidade, imageSide="left", imageRightPadding=12,
                                      imageBottomPadding=0))
    else:
        itens.extend(identidade)
    itens.append(Spacer(1, (7 if curto else 4) * mm))
    for campo, rotulo, valor in secoes:
        if campo == "objetivo":
            itens.append(Paragraph(rotulo.upper(), perfil_titulo))
            itens.append(Paragraph(escape(valor), perfil))
            continue
        itens.append(Paragraph(rotulo.upper(), secao))
        if modelo != "Estilizado":
            divisor = HRFlowable(width="100%", thickness=0.5, color=cor_divisoria, spaceAfter=6)
            divisor.keepWithNext = True
            itens.append(divisor)
        if campo == "experiencias":
            itens.extend(montar_experiencias(valor, normal))
            continue
        for linha in valor.splitlines():
            if linha.strip():
                texto = escape(linha.strip())
                itens.append(Paragraph(texto, normal, bulletText="•" if campo in {"competencias", "cursos", "idiomas"} else None))
    return itens


def _escrever_pdf(destino, itens):
    SimpleDocTemplate(destino, pagesize=(210 * mm, 297 * mm), rightMargin=19 * mm,
        leftMargin=19 * mm, topMargin=18 * mm, bottomMargin=18 * mm,
        title="Currículo", author="").build(itens)


def curriculo_em_memoria(pessoa, modelo=MODELOS_PDF[0], foto=None):
    buffer = BytesIO()
    _escrever_pdf(buffer, _montar_curriculo(pessoa, modelo, foto))
    return buffer.getvalue()


def gerar_curriculo(pessoa, destino, modelo=MODELOS_PDF[0], foto=None):
    itens = _montar_curriculo(pessoa, modelo, foto)
    destino = Path(destino)
    destino.parent.mkdir(parents=True, exist_ok=True)
    fd, temporario = tempfile.mkstemp(suffix=".pdf", dir=destino.parent)
    os.close(fd)
    try:
        _escrever_pdf(temporario, itens)
        os.replace(temporario, destino)
    finally:
        Path(temporario).unlink(missing_ok=True)
    return str(destino)
