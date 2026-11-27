"""Verifica o executável Windows com controles nativos e dados inteiramente fictícios."""

import argparse
import ctypes as ct
from ctypes import wintypes as wt
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
from time import monotonic, sleep

from openpyxl import load_workbook
from PIL import Image, ImageDraw, ImageGrab
from pypdf import PdfReader

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "python"))
from banco import Repositorio  # Leitor de referência da versão Python.
from dominio import Candidato

API = ct.WinDLL("user32", use_last_error=True)
EnumProc = ct.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)


def nativa(nome, retorno, *tipos):
    funcao = getattr(API, nome)
    funcao.restype = retorno
    funcao.argtypes = tipos
    return funcao


enviar = nativa("SendMessageW", wt.LPARAM, wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM)
postar = nativa("PostMessageW", wt.BOOL, wt.HWND, wt.UINT, wt.WPARAM, wt.LPARAM)
janelas = nativa("EnumWindows", wt.BOOL, EnumProc, wt.LPARAM)
filhos = nativa("EnumChildWindows", wt.BOOL, wt.HWND, EnumProc, wt.LPARAM)
classe = nativa("GetClassNameW", ct.c_int, wt.HWND, wt.LPWSTR, ct.c_int)
thread_processo = nativa("GetWindowThreadProcessId", wt.DWORD, wt.HWND, ct.POINTER(wt.DWORD))
visivel = nativa("IsWindowVisible", wt.BOOL, wt.HWND)
habilitado = nativa("IsWindowEnabled", wt.BOOL, wt.HWND)
get_dpi = nativa("GetDpiForWindow", wt.UINT, wt.HWND)
get_style = nativa("GetWindowLongW", ct.c_long, wt.HWND, ct.c_int)
get_id = nativa("GetDlgCtrlID", ct.c_int, wt.HWND)
get_pai = nativa("GetParent", wt.HWND, wt.HWND)
get_rect = nativa("GetWindowRect", wt.BOOL, wt.HWND, ct.POINTER(wt.RECT))
mover = nativa("MoveWindow", wt.BOOL, wt.HWND, ct.c_int, ct.c_int, ct.c_int, ct.c_int, wt.BOOL)
dialog_item = nativa("GetDlgItem", wt.HWND, wt.HWND, ct.c_int)


class InfoThread(ct.Structure):
    _fields_ = [
        ("cbSize", wt.DWORD), ("flags", wt.DWORD), ("active", wt.HWND),
        ("focus", wt.HWND), ("capture", wt.HWND), ("menu", wt.HWND),
        ("move_size", wt.HWND), ("caret", wt.HWND), ("caret_rect", wt.RECT),
    ]


info_thread = nativa("GetGUIThreadInfo", wt.BOOL, wt.DWORD, ct.POINTER(InfoThread))
dpi_processo = nativa("SetProcessDpiAwarenessContext", wt.BOOL, ct.c_void_p)

WM_COMMAND = 0x0111
WM_CLOSE = 0x0010
WM_SETTEXT = 0x000C
WM_KEYDOWN = 0x0100
VK_TAB = 9
WM_GETTEXT = 0x000D
WM_GETTEXTLENGTH = 0x000E
BM_CLICK = 0x00F5
EM_SETSEL = 0x00B1
EM_REPLACESEL = 0x00C2
CB_GETCURSEL = 0x0147
CB_SETCURSEL = 0x014E
CB_GETLBTEXT = 0x0148
CB_GETLBTEXTLEN = 0x0149
CBN_SELCHANGE = 1
LVM_GETITEMCOUNT = 0x1004
BM_GETCHECK = 0x00F0
LVM_GETITEMSTATE = 0x102C
LVIS_STATEIMAGEMASK = 0xF000
GWL_STYLE, ES_READONLY = -16, 0x0800


def esperar(condicao, segundos=18):
    fim = monotonic() + segundos
    while monotonic() < fim:
        resultado = condicao()
        if resultado:
            return resultado
        sleep(0.025)
    raise AssertionError(f"A condição não foi satisfeita: {condicao.__code__.co_firstlineno}.")


def nome_classe(janela):
    buffer = ct.create_unicode_buffer(128)
    classe(janela, buffer, len(buffer))
    return buffer.value


def texto(janela):
    tamanho = enviar(janela, WM_GETTEXTLENGTH, 0, 0)
    if not tamanho:
        return ""
    buffer = ct.create_unicode_buffer(tamanho + 1)
    enviar(janela, WM_GETTEXT, len(buffer), ct.addressof(buffer))
    return buffer.value.replace("\r\n", "\n")


def id_processo(janela):
    pid = wt.DWORD()
    thread_processo(janela, ct.byref(pid))
    return pid.value


def enumerar(pai=None):
    lista = []

    @EnumProc
    def coletar(hwnd, _):
        if visivel(hwnd):
            lista.append(hwnd)
        return True

    if pai:
        filhos(pai, coletar, 0)
    else:
        janelas(coletar, 0)
    return lista


class Aplicativo:
    def __init__(self, exe, dados, artefatos):
        self.artefatos = artefatos
        ambiente = {**os.environ, "ONG_DADOS": str(dados)}
        self.processo = subprocess.Popen([str(exe)], cwd=dados, env=ambiente)
        try:
            self.janela = esperar(lambda: next((
                j for j in enumerar()
                if id_processo(j) == self.processo.pid and nome_classe(j) == "CurriculoSolidario"
            ), None))
        except BaseException:
            if self.processo.poll() is None:
                self.processo.terminate()
                self.processo.wait(5)
            raise

    def controles(self, classe):
        return [j for j in enumerar(self.janela) if nome_classe(j) == classe]

    def controle(self, classe, rotulo):
        return esperar(lambda: next((j for j in self.controles(classe) if texto(j) == rotulo), None))

    def clicar(self, nome):
        botao = self.controle("Button", nome)
        esperar(lambda: habilitado(self.janela) and habilitado(botao))
        assert postar(botao, BM_CLICK, 0, 0)
        sleep(0.08)

    def confirmar(self, titulo, botao=6):
        dialogo = self.dialogo(titulo)
        sleep(0.20)
        if botao == 1:
            assert postar(dialogo, WM_CLOSE, 0, 0)
        else:
            controle = esperar(lambda: dialog_item(dialogo, botao))
            enviar(dialogo, WM_COMMAND, botao, controle)
        try:
            esperar(lambda: not visivel(dialogo) or texto(dialogo) != titulo, 5)
        except AssertionError as erro:
            botoes = [(j, get_id(j), texto(j)) for j in enumerar(dialogo) if nome_classe(j) == "Button"]
            raise AssertionError(f"O diálogo {titulo!r} não fechou. Botões: {botoes!r}.") from erro

    def preencher(self, controle, valor):
        buffer = ct.create_unicode_buffer(valor.replace("\n", "\r\n"))
        assert enviar(controle, WM_SETTEXT, 0, ct.addressof(buffer))

    def entradas(self, n):
        def todos():
            campos = [j for j in self.controles("Edit") if get_style(j, GWL_STYLE) & ES_READONLY == 0]
            return campos if len(campos) == n else None

        return esperar(todos)

    def menu(self, rotulo):
        def selecionado(menu):
            i = enviar(menu, CB_GETCURSEL, 0, 0)
            if i < 0:
                return None
            tamanho = enviar(menu, CB_GETLBTEXTLEN, i, 0)
            if tamanho < 0:
                return None
            buffer = ct.create_unicode_buffer(tamanho + 1)
            enviar(menu, CB_GETLBTEXT, i, ct.addressof(buffer))
            return buffer.value

        return esperar(lambda: next((j for j in self.controles("ComboBox") if selecionado(j) == rotulo), None))

    def selecionar(self, rotulo, indice):
        menu = self.menu(rotulo)
        assert enviar(menu, CB_SETCURSEL, indice, 0) == indice
        assert postar(get_pai(menu), WM_COMMAND, get_id(menu) | (CBN_SELCHANGE << 16), menu)

    def dialogo(self, titulo):
        def local():
            return [(j, texto(j)) for j in enumerar()
                    if id_processo(j) == self.processo.pid and nome_classe(j) == "#32770"]
        try:
            return esperar(lambda: next((j for j, nome in local() if nome == titulo), None))
        except AssertionError as erro:
            raise AssertionError(f"Diálogo esperado: {titulo!r}. Diálogos encontrados: {local()!r}.") from erro

    def arquivo(self, titulo, caminho):
        janela = self.dialogo(titulo)

        def campo_nome():
            entradas = [j for j in enumerar(janela) if nome_classe(j) == "Edit"]
            return next((j for j in entradas if get_id(j) == 0x0480),
                        next((j for j in entradas if nome_classe(get_pai(j)) == "ComboBox"),
                             entradas[0] if len(entradas) == 1 else None))

        entrada = esperar(campo_nome)
        buffer = ct.create_unicode_buffer(str(caminho))
        enviar(entrada, EM_SETSEL, 0, -1)
        enviar(entrada, EM_REPLACESEL, 1, ct.addressof(buffer))
        assert texto(entrada) == str(caminho)
        assert postar(janela, WM_COMMAND, 1, dialog_item(janela, 1) or 0)

    def dimensoes(self, largura, altura=None):
        rect = wt.RECT()
        get_rect(self.janela, ct.byref(rect))
        dpi = get_dpi(self.janela)
        assert mover(self.janela, rect.left, rect.top, int(largura * dpi / 96),
                     round(altura * dpi / 96) if altura else rect.bottom - rect.top, True)

    def foco(self):
        estado = InfoThread(cbSize=ct.sizeof(InfoThread))
        thread = thread_processo(self.janela, None)
        assert info_thread(thread, ct.byref(estado))
        return estado.focus

    def tab(self, prox):
        atual = esperar(self.foco)
        assert postar(atual, WM_KEYDOWN, VK_TAB, 0)
        esperar(lambda: self.foco() == prox)

    def capturar(self, nome):
        if self.artefatos:
            self.artefatos.mkdir(parents=True, exist_ok=True)
            try:
                ImageGrab.grab(window=self.janela).save(self.artefatos / f"{nome}.png")
            except OSError as erro:
                print(f"Captura {nome}: {erro}", file=sys.stderr)

    def fechar(self):
        if self.processo.poll() is None:
            postar(self.janela, WM_CLOSE, 0, 0)
            assert self.processo.wait(8) == 0


def conteudo_pdf(caminho, foto):
    esperar(caminho.is_file)
    doc = PdfReader(caminho)
    assert all(abs(float(page.mediabox.width) - 595.28) < 0.1 for page in doc.pages)
    assert bool(doc.pages[0].images) == foto
    return "\n".join(p.extract_text() for p in doc.pages)


def testar(app, raiz):
    base = raiz / "candidatos.xlsx"
    antigo = raiz / "origem.db"
    with sqlite3.connect(antigo, autocommit=True) as banco:
        banco.execute("CREATE TABLE candidatos (nome_completo TEXT, telefone TEXT, cpf TEXT)")
        banco.execute("INSERT INTO candidatos VALUES ('Cadastro antigo', '000012', 'CPF fictício')")
    banco.close()
    bytes_antigos = antigo.read_bytes()

    app.clicar("Dados e cópias de segurança")
    app.clicar("Importar cadastros da versão antiga")
    app.arquivo("Selecionar base antiga", antigo)
    app.confirmar("Importar cadastros antigos?")
    app.confirmar("Importação concluída", 1)
    assert antigo.read_bytes() == bytes_antigos
    assert Repositorio(base).listar()[0].telefone == "000012"

    preexistente = raiz / "base-do-python.xlsx"
    Repositorio(preexistente).salvar(Candidato(nome="Base da versão Python", cidade="São Paulo, SP", competencias="=1+1"))
    app.clicar("Restaurar cópia")
    app.arquivo("Selecionar cópia de segurança", preexistente)
    app.confirmar("Restaurar esta cópia?")
    app.controle("Static", next(
        (f"Cópia restaurada. Volte à busca para consultar os cadastros.\nA base anterior foi guardada como {p.name}."
         for p in esperar(lambda: list(raiz.glob("candidatos-antes-da-restauracao-*.xlsx")))),
        "Cópia restaurada. Volte à busca para consultar os cadastros."
    ))
    assert base.read_bytes() == preexistente.read_bytes()
    app.clicar("Início")

    app.dimensoes(740, 510)
    app.clicar("Novo currículo")
    app.clicar("Continuar →")
    app.controle("Static", "Informe o nome que a pessoa deseja usar no currículo.")
    nome, cidade, telefone, referencia, email = app.entradas(5)
    esperar(lambda: app.foco() == nome)
    for campo in (cidade, telefone, referencia, email):
        app.tab(campo)
    limite = wt.RECT()
    posicao = wt.RECT()
    assert get_rect(app.controles("CurriculoSolidarioFormulario")[0], ct.byref(limite))
    assert get_rect(email, ct.byref(posicao))
    assert limite.top <= posicao.top < posicao.bottom <= limite.bottom
    app.dimensoes(740, 675)
    app.preencher(nome, "Pessoa <Exemplo> & Teste")
    app.preencher(cidade, "São Paulo, SP")
    app.preencher(telefone, "000089")
    app.preencher(referencia, "ONG fictícia · (11) 0000-0000")
    app.preencher(email, "pessoa..teste@example.test")
    app.clicar("Continuar →")
    app.controle("Static", "Confira o telefone. Ex.: (11) 9XXXX-XXXX ou +55 11 3XXX-XXXX. O campo é opcional.")
    app.preencher(telefone, "0800 000 0089")
    app.clicar("Continuar →")
    app.controle("Static", "Confira o e-mail. Ex.: nome@example.org. O campo é opcional.")
    app.preencher(email, "pessoa@example.test")
    app.capturar("rust-contato-compacto")
    app.clicar("Continuar →")

    app.selecionar("Escolher cargo sugerido", 4)
    app.clicar("Usar cargo")
    esperar(lambda: texto(app.entradas(1)[0]) == "Auxiliar de estoque")
    app.clicar("Continuar →")
    formacao, cursos = app.entradas(2)
    app.preencher(formacao, "Ensino fundamental incompleto")
    app.preencher(cursos, "Informática básica")
    app.clicar("Continuar →")

    app.clicar("Entrevista guiada")
    atividade, tarefa, materiais, destino, frases = app.entradas(5)
    app.preencher(atividade, "Triagem")
    app.preencher(tarefa, "Eu separava caixas e papelão")
    app.preencher(materiais, "com luvas")
    app.preencher(destino, "para reciclagem")
    app.clicar("Montar frase")
    esperar(lambda: texto(frases) == "Separação de caixas e papelão com luvas para reciclagem.")
    assert texto(tarefa) == texto(materiais) == texto(destino) == ""
    app.clicar("Continuar →")
    esperar(lambda: texto(app.entradas(4)[0]) == "Triagem")
    app.clicar("Adicionar ao currículo")

    app.clicar("Partir de um setor")
    app.selecionar("Escolha um setor", 11)
    def tarefas_sugeridas():
        botoes = [j for j in app.controles("Button") if len(texto(j)) > 80]
        return botoes if len(botoes) == 4 else None

    sugeridas = esperar(tarefas_sugeridas)
    assert not any(enviar(j, BM_GETCHECK, 0, 0) for j in sugeridas)
    assert texto(app.entradas(4)[1]) == "Coleta e triagem de recicláveis"
    for marcada in sugeridas[1:3]:
        assert postar(marcada, BM_CLICK, 0, 0)
    esperar(lambda: all(enviar(j, BM_GETCHECK, 0, 0) == 1 for j in sugeridas[1:3]))
    app.selecionar("Mês", 7)
    app.selecionar("Ano", 4)
    app.clicar("Atividade atual")
    app.clicar("Adicionar ao currículo")

    app.clicar("Partir de um setor")
    app.selecionar("Escolha um setor", 1)
    app.clicar("Cancelar")
    app.confirmar("Descartar o que foi preenchido?")

    app.clicar("Preencher em branco")
    atividade, empresa, periodo, tarefas = app.entradas(4)
    app.preencher(atividade, "Plantio")
    app.preencher(empresa, "Horta comunitária")
    app.preencher(periodo, "Fins de semana em 2024")
    app.preencher(tarefas, "Rega de mudas.")
    app.clicar("Adicionar ao currículo")
    lista_exp = esperar(lambda: next(iter(app.controles("SysListView32")), None))
    esperar(lambda: enviar(lista_exp, LVM_GETITEMCOUNT, 0, 0) == 3)
    app.clicar("Editar")
    esperar(lambda: texto(app.entradas(4)[2]) == "Fins de semana em 2024")
    assert texto(app.entradas(4)[0]) == "Plantio"
    app.clicar("Salvar alterações")
    app.clicar("↑ Subir")
    app.clicar("↓ Descer")
    app.capturar("rust-experiencias")
    app.clicar("Continuar →")

    habilidades, idiomas = app.entradas(2)
    app.preencher(habilidades, "Separação de caixas\nRega e jardinagem")
    app.preencher(idiomas, "Libras - Básico")
    app.clicar("Continuar →")
    app.clicar("Prévia A4")
    esperar(lambda: any(texto(j).startswith("Página 1 de ") for j in app.controles("Static")))
    app.capturar("rust-previa-compacta")
    app.clicar("Dados do currículo")

    app.clicar("Adaptar para vaga")
    cargo, anuncio = app.entradas(2)
    app.preencher(cargo, "Auxiliar de triagem")
    app.preencher(anuncio, "Separações de CAIXAS")
    app.clicar("Comparar com cadastro")
    app.controle("Button", "Usar nesta versão")
    listas = app.controles("SysListView32")
    assert [enviar(j, LVM_GETITEMCOUNT, 0, 0) for j in listas] == [3, 2]
    for lista, esperados in zip(listas, ([2, 2, 1], [2, 1])):
        assert [enviar(lista, LVM_GETITEMSTATE, i, LVIS_STATEIMAGEMASK) >> 12
                for i in range(len(esperados))] == esperados
    app.clicar("← Voltar ao anúncio")
    esperar(lambda: texto(app.entradas(2)[1]) == "Separações de CAIXAS")
    app.clicar("Comparar com cadastro")
    app.clicar("Usar nesta versão")
    app.selecionar("Clássico", 1)

    pdf_vaga = raiz / "curriculo-vaga.pdf"
    app.clicar("Salvar e gerar PDF")
    app.arquivo("Salvar currículo em PDF", pdf_vaga)
    texto_vaga = conteudo_pdf(pdf_vaga, foto=False)
    assert "auxiliar de triagem" in texto_vaga and "Triagem" in texto_vaga
    assert "Plantio" not in texto_vaga and "Separação de caixas" in texto_vaga
    app.controle("Button", "Abrir PDF")
    app.controle("Button", "Abrir pasta")

    app.selecionar("Vaga · Auxiliar de triagem", 0)
    app.selecionar("Estilizado", 2)
    jpg = raiz / "foto.jpg"
    retrato = Image.new("RGB", (180, 96), (230, 16, 27))
    ImageDraw.Draw(retrato).rectangle((90, 0, 179, 95), fill=(23, 100, 120))
    exif = retrato.getexif()
    exif[274] = 6
    retrato.save(jpg, exif=exif)
    app.clicar("Selecionar foto")
    app.arquivo("Selecionar foto para o currículo", jpg)
    app.controle("Button", "Trocar foto")
    app.dimensoes(1050)
    esperar(lambda: any(texto(j).startswith("Página 1 de ") for j in app.controles("Static")))
    app.capturar("rust-previa-larga")
    pdf_geral = raiz / "curriculo-geral.pdf"
    app.clicar("Salvar e gerar PDF")
    app.arquivo("Salvar currículo em PDF", pdf_geral)
    texto_geral = conteudo_pdf(pdf_geral, foto=True)
    assert "Pessoa <Exemplo> & Teste" in texto_geral and "Libras - Básico" in texto_geral
    assert "Plantio | Horta comunitária" in texto_geral and "Fins de semana em 2024" in texto_geral
    assert "jul/" in texto_geral and "atual" in texto_geral
    foto_exportada = PdfReader(pdf_geral).pages[0].images[0].image.convert("RGB")
    assert foto_exportada.size == (450, 600)
    assert foto_exportada.getpixel((225, 150))[0] > 140 and foto_exportada.getpixel((225, 450))[0] < 100
    assert not foto_exportada.getexif()
    p = Repositorio(base).listar("Pessoa")[0]
    assert p.objetivo == "Auxiliar de estoque"
    assert p.competencias == "Separação de caixas\nRega e jardinagem"
    wb = load_workbook(base)
    aba = wb["Pessoas"]
    assert aba.freeze_panes == "B2" and aba.auto_filter.ref == "A1:M3"
    assert any(c.value == "=1+1" and c.data_type == "s" for c in aba["K"])
    wb.close()

    app.clicar("Editar experiências")
    app.clicar("Editar como texto")
    entrada, = app.entradas(1)
    app.preencher(entrada, texto(entrada) + "\n\n" + "Texto de teste para validar a visualização A4.\n" * 100)
    app.clicar("Voltar à revisão")
    proxima = app.controle("Button", "›")
    esperar(lambda: habilitado(proxima))
    total = next(texto(j).rsplit(" ", 1)[-1] for j in app.controles("Static") if texto(j).startswith("Página 1 de "))
    assert int(total) > 1
    app.clicar("›")
    app.controle("Static", f"Página 2 de {total}")
    app.selecionar("Largura", 3)
    app.menu("150%")
    app.clicar("‹")
    app.controle("Static", f"Página 1 de {total}")

    app.clicar("Editar contatos")
    app.preencher(app.entradas(5)[0], "Pessoa com nome social")
    app.clicar("Voltar à revisão")
    app.clicar("Salvar cadastro")
    esperar(lambda: Repositorio(base).listar("nome social"))
    app.clicar("Sair")
    app.confirmar("Encerrar o atendimento?")

    app.clicar("Buscar cadastro")
    app.preencher(app.entradas(1)[0], "NOME SOCIAL")
    app.clicar("Buscar")
    app.controle("Static", "1 cadastro(s). Selecione um resultado para abrir.")
    app.clicar("Abrir cadastro")
    esperar(lambda: texto(app.entradas(5)[0]) == "Pessoa com nome social")
    app.clicar("Sair")
    app.clicar("Buscar cadastro")
    app.preencher(app.entradas(1)[0], "nome social")
    app.clicar("Buscar")
    app.controle("Static", "1 cadastro(s). Selecione um resultado para abrir.")
    app.clicar("Excluir cadastro")
    app.confirmar("Excluir cadastro?")
    app.controle("Static", "Nenhum resultado. Confira o nome ou limpe a busca.")
    assert not Repositorio(base).listar("nome social")
    app.clicar("Dados e cópias")
    copia = raiz / "copia-externa.xlsx"
    app.clicar("Salvar cópia de segurança")
    app.arquivo("Salvar cópia de segurança", copia)
    esperar(copia.is_file)
    assert copia.read_bytes() == base.read_bytes()
    app.clicar("Início")
    app.clicar("Novo currículo")
    app.preencher(app.entradas(5)[0], "Alteração fictícia pendente")
    app.clicar("Sair")
    app.confirmar("Sair sem salvar?", 7)
    assert texto(app.entradas(5)[0]) == "Alteração fictícia pendente"
    app.clicar("Sair")
    app.confirmar("Sair sem salvar?")
    app.controle("Button", "Novo currículo")
    assert not Repositorio(base).listar("alteração fictícia pendente")
    app.fechar()


def main():
    dpi_processo(ct.c_void_p(-4))
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executavel", type=Path)
    parser.add_argument("--capturar", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="curriculo-rust-teste-") as pasta:
        app = Aplicativo(args.executavel.resolve(strict=True), Path(pasta), args.capturar)
        try:
            testar(app, Path(pasta))
        except BaseException:
            app.capturar("rust-falha")
            if app.processo.poll() is None:
                app.processo.terminate()
                app.processo.wait(5)
            raise
    print("Interface, planilhas legadas, importação e PDFs verificados.")


if __name__ == "__main__":
    main()
