"""Teste de navegação real em Tk, com dados fictícios e pasta temporária."""
import sys
import tempfile
from pathlib import Path
from time import monotonic, sleep
from unittest.mock import patch
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import tkinter as tk
from tkinter import ttk
from PIL import Image
from pypdf import PdfReader
from banco import Repositorio
from experiencias import MESES, PRESETS
from interface import Aplicacao, ETAPAS
from interface_previa import PreviaA4


def botao(widget, texto):
    for filho in widget.winfo_children():
        if isinstance(filho, ttk.Button) and filho.cget("text") == texto:
            return filho
        encontrado = botao(filho, texto)
        if encontrado:
            return encontrado
    return None


def verificar_largura(widget):
    for filho in widget.winfo_children():
        if isinstance(filho, (ttk.Label, ttk.Button)) and filho.winfo_ismapped():
            assert filho.winfo_width() >= filho.winfo_reqwidth(), filho.cget("text")
        verificar_largura(filho)


def controles(widget, tipo):
    for filho in widget.winfo_children():
        if isinstance(filho, tipo):
            yield filho
        yield from controles(filho, tipo)


def selecionar(controle, valor):
    controle.set(valor)
    controle.event_generate("<<ComboboxSelected>>")


def esperar(root, condicao, segundos=15):
    fim = monotonic() + segundos
    while monotonic() < fim:
        root.update()
        if condicao():
            return
        sleep(0.025)
    raise AssertionError("A interface não concluiu a operação a tempo.")


def capturar(janela, nome):
    if "--capturar" in sys.argv:
        from PIL import ImageGrab
        janela.lift()
        janela.update()
        Path("tmp").mkdir(exist_ok=True)
        ImageGrab.grab(window=janela.winfo_id()).save(Path("tmp") / f"{nome}.png")


def texto_pdf(caminho):
    return "\n".join(pagina.extract_text() for pagina in PdfReader(caminho).pages)


def escolher_modo(root, modo):
    botao(root, "Configurar preenchimento").invoke()
    dialogo = next(controles(root, tk.Toplevel))
    for opcao in controles(dialogo, ttk.Radiobutton):
        if opcao.cget("text") == modo:
            opcao.invoke()
    botao(dialogo, "Aplicar").invoke()
    root.update()


with tempfile.TemporaryDirectory() as pasta:
    root = tk.Tk()
    app = Aplicacao(root, Repositorio(Path(pasta) / "teste.xlsx"))
    root.tk.call("tk", "scaling", 1.67)
    root.geometry("720x580")
    root.update()
    app.novo()
    root.update()
    botao(root, "Continuar →").invoke()
    assert app.etapa == 0
    assert app.erros["nome"].winfo_manager() == "pack"
    app.campos["nome"].focus_force()
    root.update()
    for chave in ("cidade", "telefone", "contato_referencia", "email"):
        root.focus_get().event_generate("<Tab>")
        root.update()
        assert root.focus_get() == app.campos[chave], (chave, root.focus_get())
    email = app.campos["email"]
    canvas = email.master.master
    assert email.winfo_rooty() + email.winfo_height() <= canvas.winfo_rooty() + canvas.winfo_height()
    capturar(root, "interface")
    app.campos["nome"].insert(0, "Pessoa Exemplo")
    for etapa in range(5):
        if etapa == 1:
            selecionar(next(controles(root, ttk.Combobox)), "Auxiliar de cozinha")
            botao(root, "Usar cargo").invoke()
            assert tuple(app.campos) == ("objetivo",)
            assert "auxiliar de cozinha" in app.pessoa.perfil_profissional
        elif etapa == 2:
            escolaridade, cursos = controles(root, ttk.Combobox)
            selecionar(escolaridade, "Ensino médio completo")
            botao(escolaridade.master, "Adicionar sugestão").invoke()
            assert app.pessoa.formacao == "Ensino médio completo"
            selecionar(cursos, "Informática básica")
            botao(cursos.master, "Adicionar sugestão").invoke()
            assert app.pessoa.cursos == "Informática básica"
        elif etapa == 4:
            habilidades, idiomas = controles(root, ttk.Combobox)
            assert "Preparo de ingredientes" in habilidades.cget("values")
            selecionar(habilidades, "Preparo de ingredientes")
            for _ in range(2):
                botao(habilidades.master, "Adicionar sugestão").invoke()
            assert app.pessoa.competencias == "Preparo de ingredientes"
            selecionar(idiomas, "Espanhol - Básico")
            botao(idiomas.master, "Adicionar sugestão").invoke()
            assert app.pessoa.idiomas == "Espanhol - Básico"
        botao(root, "Continuar →").invoke()
        root.update()
    assert app.pessoa.nome == "Pessoa Exemplo"
    botao(root, "Editar experiências").invoke()
    root.update()
    assert botao(root, "Adicionar experiência por preset")
    escolher_modo(root, "Personalizado")
    botao(root, "+ Adicionar experiência com ajuda").invoke()
    dialogo = next(w for w in root.winfo_children() if isinstance(w, tk.Toplevel))
    corpo = dialogo.winfo_children()[0]
    entrada = next(w for w in corpo.winfo_children() if isinstance(w, ttk.Entry))
    entrada.insert(0, "Apoio na cozinha")
    botao(dialogo, "Adicionar ao currículo").invoke()
    escolher_modo(root, "Com presets")
    botao(root, "Adicionar experiência por preset").invoke()
    dialogo = next(controles(root, tk.Toplevel))
    root.update()
    verificar_largura(dialogo)
    funcao, contexto, mes_inicio, ano_inicio, mes_fim, ano_fim = controles(dialogo, ttk.Combobox)
    funcao.set(next(iter(PRESETS)))
    funcao.event_generate("<<ComboboxSelected>>")
    mes_inicio.set(MESES[2])
    ano_inicio.set("2021")
    mes_fim.set(MESES[8])
    ano_fim.set("2023")
    tarefas = next(controles(dialogo, tk.Text))
    assert tarefas.get("1.0", "end-1c") == "\n".join(next(iter(PRESETS.values())))
    tarefas.delete("1.0", "end")
    tarefas.insert("1.0", "Organização de ingredientes.")
    botao(dialogo, "Adicionar ao currículo").invoke()
    botao(root, "Adicionar experiência por preset").invoke()
    dialogo = next(controles(root, tk.Toplevel))
    funcao, contexto, *_ = controles(dialogo, ttk.Combobox)
    reciclagem = "Coleta e triagem de recicláveis"
    selecionar(funcao, reciclagem)
    contexto.set("Cooperativa ou associação")
    tarefas = next(controles(dialogo, tk.Text))
    assert tarefas.get("1.0", "end-1c") == "\n".join(PRESETS[reciclagem])
    tarefas.delete("1.0", "end")
    tarefas.insert("1.0", "Separação de papel e plástico.")
    botao(dialogo, "Adicionar ao currículo").invoke()
    botao(root, "Iniciar entrevista guiada").invoke()
    dialogo = next(controles(root, tk.Toplevel))
    respostas = ("Logística de doações", "Eu conferia as entregas", "uma lista de pedidos", "organizar os lotes")
    for campo, resposta in zip(controles(dialogo, ttk.Entry), respostas):
        campo.insert(0, resposta)
    frase = "Conferência das entregas com uma lista de pedidos para organizar os lotes."
    tarefas = next(controles(dialogo, tk.Text))
    for _ in range(2):
        botao(dialogo, "Montar frase").invoke()
    assert tarefas.get("1.0", "end-1c") == frase
    tarefas.delete("1.0", "end")
    tarefas.insert("1.0", frase.replace("organizar os lotes", "preparar os lotes"))
    capturar(dialogo, "entrevista-guiada")
    botao(dialogo, "Adicionar ao currículo").invoke()
    botao(root, "Voltar à revisão").invoke()
    assert app.etapa == 5
    experiencia = "Apoio na cozinha\n\nAuxiliar de cozinha | mar/2021 - set/2023\n- Organização de ingredientes."
    experiencia += "\n\nColeta e triagem de recicláveis | Cooperativa ou associação\n- Separação de papel e plástico."
    experiencia += "\n\nLogística de doações\n- Conferência das entregas com uma lista de pedidos para preparar os lotes."
    assert app.pessoa.experiencias == experiencia
    assert app.status.cget("text") == "Alterações pendentes"
    assert any("Como a empresa pode retornar?" in rotulo.cget("text") for rotulo in controles(root, ttk.Label))
    assert "apoio na cozinha" in app.pessoa.perfil_profissional
    assert "preparo de ingredientes" in app.pessoa.perfil_profissional
    assert "Informática básica" in app.pessoa.perfil_profissional
    assert any(rotulo.cget("text") == app.pessoa.perfil_profissional for rotulo in controles(root, ttk.Label))
    botao(root, "Editar objetivo").invoke()
    assert tuple(app.campos) == ("objetivo",)
    botao(root, "Voltar à revisão").invoke()

    with patch("interface.filedialog.asksaveasfilename", return_value=""):
        botao(root, "Salvar e gerar PDF").invoke()
    assert not app.repo.caminho.exists()

    destino = Path(pasta) / "curriculo.pdf"
    with patch("interface.filedialog.asksaveasfilename", return_value=str(destino)):
        with patch("curriculo.gerar_curriculo", side_effect=PermissionError):
            botao(root, "Salvar e gerar PDF").invoke()
        assert app.repo.listar()[0].experiencias == experiencia
        assert "PDF pendente" in app.status.cget("text")
        botao(root, "Salvar e gerar PDF").invoke()
    assert destino.read_bytes().startswith(b"%PDF")
    with patch("interface.os.startfile", create=True) as abrir:
        botao(root, "Abrir PDF").invoke()
        botao(root, "Abrir pasta").invoke()
        assert [args.args[0] for args in abrir.call_args_list] == [destino, destino.parent]

    modelos = next(controles(root, ttk.Combobox))
    modelos.set("Com foto")
    modelos.event_generate("<<ComboboxSelected>>")
    with patch("interface.messagebox.showwarning") as avisar:
        botao(root, "Salvar e gerar PDF").invoke()
        avisar.assert_called_once()
    imagem = Path(pasta) / "foto.png"
    Image.new("RGB", (120, 160), "#155451").save(imagem)
    with patch("interface.filedialog.askopenfilename", return_value=str(imagem)):
        botao(root, "Selecionar foto").invoke()
    foto_pdf = Path(pasta) / "curriculo-com-foto.pdf"
    with patch("interface.filedialog.asksaveasfilename", return_value=str(foto_pdf)):
        botao(root, "Salvar e gerar PDF").invoke()
    assert foto_pdf.read_bytes().startswith(b"%PDF")

    root.geometry("1060x740")
    root.update()
    selecionar(next(controles(root, ttk.Combobox)), "Estilizado")
    root.update()
    for titulo, anuncio, aparece, ausente in (
        ("Auxiliar de logística", "Conferência de entregas e pedidos.", "Logística de doações", "Coleta e triagem"),
        ("Triagem de recicláveis", "Separação de papéis e plastico.", "Coleta e triagem", "Logística de doações"),
    ):
        botao(root, "Adaptar para vaga").invoke()
        dialogo = next(controles(root, tk.Toplevel))
        campo = next(controles(dialogo, ttk.Entry))
        campo.delete(0, "end")
        campo.insert(0, titulo)
        next(controles(dialogo, tk.Text)).insert("1.0", anuncio)
        botao(dialogo, "Comparar com cadastro").invoke()
        root.update()
        assert any("Em comum: " in item.cget("text") for item in controles(dialogo, ttk.Label))
        verificar_largura(dialogo)
        capturar(dialogo, "adaptar-para-vaga")
        botao(dialogo, "Usar nesta versão").invoke()
        assert app.pessoa.objetivo == "Auxiliar de cozinha"
        assert app.pessoa.experiencias == experiencia
        assert aparece in app.pessoa_para_pdf().experiencias
        assert ausente not in app.pessoa_para_pdf().experiencias
        alvo = Path(pasta) / f"{titulo}.pdf"
        with patch("interface.filedialog.asksaveasfilename", return_value=str(alvo)) as caixa:
            botao(root, "Salvar e gerar PDF").invoke()
            assert caixa.call_args.kwargs["initialfile"] == f"Curriculo - {titulo}.pdf"
        texto = texto_pdf(alvo)
        assert titulo.lower() in texto.lower() and aparece in texto and ausente not in texto

    assert len(app.versoes_vaga) == 2
    salvo = app.repo.listar()[0]
    assert salvo.objetivo == "Auxiliar de cozinha" and salvo.experiencias == experiencia
    seletor = list(controles(root, ttk.Combobox))[1]
    selecionar(seletor, "Currículo geral")
    root.update()
    assert app.pessoa_para_pdf() is app.pessoa
    previa = next(controles(root, PreviaA4))
    esperar(root, lambda: previa.total == 1 and previa.foto_tk is not None)
    verificar_largura(root)
    capturar(root, "previa-a4")

    app.pessoa.experiencias = "Tarefa fictícia de preparação e organização de materiais.\n" * 110
    app.formulario()
    root.geometry("720x580")
    root.update()
    botao(root, "Prévia A4").invoke()
    previa = next(controles(root, PreviaA4))
    esperar(root, lambda: previa.total > 1 and previa.foto_tk is not None)
    assert previa.canvas.winfo_height() >= 120
    tamanho_inicial = previa.ultimo_tamanho
    selecionar(previa.zoom, "150%")
    esperar(root, lambda: previa.ultimo_tamanho != tamanho_inicial)
    previa.proxima.invoke()
    esperar(root, lambda: previa.trabalho is None and previa.numero == 1 and 1 in previa.paginas)
    assert previa.contador.cget("text") == f"2 / {previa.total}"
    previa.anterior.invoke()
    assert previa.numero == 0 and previa.trabalho is None
    capturar(root, "previa-a4-pequena")
    app.pessoa.experiencias = experiencia

    app.fechar()
    root = tk.Tk()
    app = Aplicacao(root, Repositorio(Path(pasta) / "teste.xlsx"))
    botao(root, "Buscar cadastro").invoke()
    root.update()
    botao(root, "Abrir cadastro").invoke()
    assert app.pessoa.nome == "Pessoa Exemplo"
    assert app.foto is None
    botao(root, "Sair").invoke()
    botao(root, "Dados e cópias de segurança").invoke()
    root.update()
    copia = Path(pasta) / "copia.xlsx"
    with patch("interface.filedialog.asksaveasfilename", return_value=str(copia)):
        botao(root, "Salvar cópia de segurança").invoke()
    alterada = app.repo.listar()[0]
    alterada.nome = "Nome alterado"
    app.repo.salvar(alterada)
    with patch("interface.filedialog.askopenfilename", return_value=str(copia)):
        with patch("interface.messagebox.askyesno", return_value=True):
            botao(root, "Restaurar cópia").invoke()
    botao(root, "Voltar ao início").invoke()
    botao(root, "Buscar cadastro").invoke()
    botao(root, "Abrir cadastro").invoke()
    assert app.pessoa.nome == "Pessoa Exemplo"
    root.geometry("720x580")
    for escala in (1.67, 2.0):
        root.tk.call("tk", "scaling", escala)
        for abrir_tela in (app.inicio, app.consulta, app.dados):
            abrir_tela()
            root.update()
            verificar_largura(root)
        app.novo()
        for etapa in range(len(ETAPAS) + 1):
            app.etapa = etapa
            app.formulario()
            root.update()
            verificar_largura(root)
        app.experiencia_assistida(presetado=True)
        dialogo = next(controles(root, tk.Toplevel))
        root.update()
        tarefas = next(controles(dialogo, tk.Text))
        tarefas.focus_force()
        root.update()
        canvas = tarefas.master.master
        assert tarefas.winfo_height() >= 70
        assert tarefas.winfo_rooty() + tarefas.winfo_height() <= canvas.winfo_rooty() + canvas.winfo_height()
        verificar_largura(dialogo)
        botao(dialogo, "Cancelar").invoke()
    root.destroy()
print("Interface: cadastro, entrevista, versões por vaga, prévia A4 e layout até 150% OK.")
