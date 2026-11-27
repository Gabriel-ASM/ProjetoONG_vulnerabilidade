"""Edição de uma versão do currículo sem alterar o cadastro."""
import tkinter as tk
from textwrap import shorten
from tkinter import ttk

from vagas import VersaoVaga, comparar_com_vaga


def editar_vaga(app):
    janela = tk.Toplevel(app.janela)
    janela.title("Adaptar currículo para uma vaga")
    janela.geometry("690x570")
    janela.minsize(500, 430)
    janela.transient(app.janela)
    janela.grab_set()
    janela.bind("<Escape>", lambda _e: janela.destroy())
    raiz = ttk.Frame(janela, padding=20)
    raiz.pack(fill="both", expand=True)

    entrada = ttk.Frame(raiz)
    entrada.pack(fill="both", expand=True)
    ttk.Label(entrada, text="Adaptar para uma vaga", style="Title.TLabel").pack(anchor="w")
    ttk.Label(entrada, text="O texto do anúncio serve para encontrar termos em comum no cadastro, neste computador.",
              style="Hint.TLabel", wraplength=480).pack(anchor="w", pady=(4, 14))
    ttk.Label(entrada, text="Cargo ou área da vaga").pack(anchor="w", pady=(0, 4))
    cargo = ttk.Entry(entrada)
    cargo.pack(fill="x")
    anterior = app.versoes_vaga.get(app.versao_atual)
    if anterior:
        cargo.insert(0, anterior.cargo)
        cargo.selection_range(0, "end")
    erro = ttk.Label(entrada, style="Error.TLabel", wraplength=425)
    erro.pack(anchor="w", pady=(3, 7))
    ttk.Label(entrada, text="Cole o anúncio (opcional)").pack(anchor="w", pady=(0, 4))
    rodape = ttk.Frame(entrada)
    rodape.pack(side="bottom", fill="x", pady=(12, 0))
    anuncio = tk.Text(entrada, wrap="word", height=4, font=("Segoe UI", 11), undo=True, padx=8, pady=7)
    anuncio.pack(fill="both", expand=True)
    anuncio.bind("<Tab>", lambda evento: (evento.widget.tk_focusNext().focus_set(), "break")[1])
    ttk.Button(rodape, text="Cancelar", style="Secondary.TButton", command=janela.destroy).pack(side="left")
    escolhas_anteriores = {}

    def comparar():
        titulo = " ".join(cargo.get().split())
        if not 0 < len(titulo) <= 135 or not titulo.isprintable():
            erro.configure(text="Informe o cargo da vaga em até 135 caracteres.")
            cargo.focus_set()
            return
        texto_anuncio = anuncio.get("1.0", "end-1c").strip()
        if len(texto_anuncio) > 15000:
            erro.configure(text="Cole até 15.000 caracteres do anúncio.")
            anuncio.focus_set()
            return
        erro.configure(text="")
        itens_por_grupo = comparar_com_vaga(app.pessoa, texto_anuncio)
        entrada.pack_forget()
        selecao = ttk.Frame(raiz)
        selecao.pack(fill="both", expand=True)
        ttk.Label(selecao, text=shorten(titulo, width=45, placeholder="…"),
                  style="Title.TLabel", wraplength=460).pack(anchor="w")
        ttk.Label(selecao, text="Escolha o que vai aparecer nesta versão. Os itens com termos em comum vêm primeiro.",
                  style="Hint.TLabel", wraplength=460).pack(anchor="w", pady=(4, 12))
        acoes = ttk.Frame(selecao)
        acoes.pack(side="bottom", fill="x", pady=(12, 0))
        corpo, vincular_rolagem = app.area_rolavel("Card.TFrame", padding=(12, 10, 12, 10), pai=selecao)
        versao = app.versoes_vaga.get(titulo.casefold())
        selecao_cargo = escolhas_anteriores.get((titulo, texto_anuncio))
        escolhas = []
        for indice, (rotulo, itens) in enumerate(zip(("Experiências", "Habilidades"), itens_por_grupo)):
            ttk.Label(corpo, text=rotulo, style="Group.TLabel").pack(anchor="w", pady=(6, 5))
            if not itens:
                ttk.Label(corpo, text="Nenhum item no cadastro.", style="CardHint.TLabel").pack(anchor="w")
            tem_correspondencia = any(item.termos for item in itens)
            registrados = (versao.experiencias, versao.habilidades)[indice] if versao else ()
            grupo = []
            for ordem, item in enumerate(itens):
                if selecao_cargo:
                    incluir = selecao_cargo[indice][ordem]
                elif versao and not texto_anuncio:
                    incluir = item.texto in registrados
                else:
                    incluir = bool(item.termos) or not tem_correspondencia
                marcado = tk.BooleanVar(corpo, incluir)
                grupo.append((item.texto, marcado))
                linha = ttk.Frame(corpo, style="Surface.TFrame")
                linha.pack(fill="x", pady=(0, 5))
                caixa = ttk.Checkbutton(linha, text="Incluir", variable=marcado, style="Vaga.TCheckbutton")
                caixa.pack(side="left", anchor="n", padx=(0, 6))
                descricao = ttk.Frame(linha, style="Surface.TFrame")
                descricao.pack(side="left", fill="x", expand=True)
                trecho = " ".join(item.texto.split())
                texto = ttk.Label(descricao, text=shorten(trecho, width=155, placeholder="…"),
                                  style="Field.TLabel", wraplength=290, justify="left")
                texto.pack(anchor="w")
                texto.bind("<Button-1>", lambda _e, controle=caixa: controle.invoke())
                if item.termos:
                    termos = ", ".join(item.termos[:6])
                    ttk.Label(descricao, text=f"Em comum: {termos}", style="CardHint.TLabel",
                              wraplength=290, justify="left").pack(anchor="w", pady=(2, 0))

                def ajustar_texto(evento, painel=descricao):
                    for rotulo in painel.winfo_children():
                        rotulo.configure(wraplength=max(160, evento.width - 3))

                descricao.bind("<Configure>", ajustar_texto)
            escolhas.append(grupo)
        vincular_rolagem()

        def voltar():
            escolhas_anteriores[titulo, texto_anuncio] = [
                [marcado.get() for _, marcado in grupo] for grupo in escolhas
            ]
            selecao.destroy()
            entrada.pack(fill="both", expand=True)
            anuncio.focus_set()

        def usar():
            experiencias, habilidades = (
                tuple(texto for texto, marcado in grupo if marcado.get()) for grupo in escolhas
            )
            janela.destroy()
            app.aplicar_versao(VersaoVaga(titulo, experiencias, habilidades))

        ttk.Button(acoes, text="← Voltar ao anúncio", style="Secondary.TButton", command=voltar).pack(side="left")
        ttk.Button(acoes, text="Usar nesta versão", style="Primary.TButton", command=usar).pack(side="right")
        primeira_escolha = next((filho for filho in corpo.winfo_children() if isinstance(filho, ttk.Frame)), None)
        if primeira_escolha:
            primeira_escolha.winfo_children()[0].focus_set()
        else:
            acoes.winfo_children()[-1].focus_set()

    ttk.Button(rodape, text="Comparar com cadastro", style="Primary.TButton", command=comparar).pack(side="right")
    cargo.focus_set()
