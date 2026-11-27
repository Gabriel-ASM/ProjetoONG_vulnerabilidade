"""Interface nativa com cadastro assistido, revisão e exportação."""
import os
import re
import tkinter as tk
from dataclasses import asdict, replace
from datetime import date
from pathlib import Path
from tkinter import ttk, messagebox, filedialog
from banco import Repositorio
from dominio import Candidato, MODELOS_PDF
from experiencias import CONTEXTOS, MESES, PRESETS, formatar_experiencia, formatar_periodo, frase_da_entrevista
from presets import CARGOS, SUGESTOES_GERAIS, habilidades_do_cargo

FUNDO = "#F3F6F8"
SUPERFICIE = "#FFFFFF"
TEXTO = "#163243"
DISCRETO = "#536B78"
PRIMARIO = "#176478"
PRIMARIO_ESCURO = "#104C5B"
PRIMARIO_CLARO = "#E2F0F4"
BORDA = "#D4E0E5"
ERRO = "#9B2727"

ETAPAS = [
    ("Como podemos chamar você?", "Somente o nome é obrigatório. Use o nome pelo qual deseja ser chamado.", [
        ("nome", "Nome no currículo *", "Nome completo ou nome social", 1),
        ("cidade", "Cidade e estado", "Ex.: São Paulo, SP. Não é necessário ter endereço fixo.", 1),
        ("telefone", "Telefone para contato", "Pode ficar em branco.", 1),
        ("contato_referencia", "Contato de referência autorizado", "Ex.: Equipe da ONG - telefone - horário. Combine antes de informar.", 1),
        ("email", "E-mail", "Se não tiver, deixe em branco.", 1)]),
    ("Que trabalho você procura?", "O perfil profissional será montado na revisão com as informações do cadastro.", [
        ("objetivo", "Área ou trabalho desejado", "Ex.: Auxiliar de cozinha, limpeza ou serviços gerais.", 2)]),
    ("O que você estudou?", "Estudos incompletos e cursos livres também podem ser incluídos.", [
        ("formacao", "Escolaridade", "Informe nível, escola (se lembrar) e situação. Ex.: Ensino fundamental incompleto.", 4),
        ("cursos", "Cursos e certificações", "Um curso por linha. Instituição e ano são opcionais.", 4)]),
    ("Conte o que você já fez", "Trabalho por conta própria, bicos, cooperativas, cuidado e atividades comunitárias também contam.", [
        ("experiencias", "Experiências de trabalho", "Para cada tarefa, conte o que a pessoa fazia, como fazia e para que servia. Inclua organização e período aproximado quando conhecidos.\nEx.: Apoio no preparo de refeições | Cozinha comunitária | 2023 - 2024\n- Separação e porcionamento de ingredientes antes do preparo.", 11)]),
    ("O que você sabe fazer?", "Valorize habilidades reais. Você pode pular o que não se aplica.", [
        ("competencias", "Habilidades", "Uma por linha. Ex.: Organização de materiais; atendimento; preparo de alimentos.", 5),
        ("idiomas", "Idiomas", "Opcional. Informe o idioma e o nível que a pessoa reconhece ter.", 3)]),
]
NOMES_ETAPAS = ("Contato", "Objetivo profissional", "Escolaridade e cursos",
                "Experiências", "Habilidades e idiomas", "Revisão")
ROTULOS_ETAPAS = ("Contato", "Objetivo", "Formação", "Experiências", "Habilidades", "Revisão")
ETAPA_POR_CAMPO = {
    chave: indice for indice, (_, _, campos) in enumerate(ETAPAS)
    for chave, *_ in campos
}


class Aplicacao:
    def __init__(self, janela, repositorio=None):
        self.janela = janela
        self.repo = repositorio or Repositorio()
        self.pessoa = None
        self.original = None
        self.campos = {}
        self.mensagem = ""
        self.editando_revisao = False
        self.pdf_pronto = None
        self.modelo_pdf = MODELOS_PDF[0]
        self.foto = None
        self.nome_foto = ""
        self.executor_previa = None
        self.usar_presets = True
        janela.title("Currículo Solidário")
        janela.geometry("1024x760")
        janela.minsize(720, 580)
        janela.configure(bg=FUNDO)
        self.configurar_estilos(janela)
        janela.protocol("WM_DELETE_WINDOW", self.fechar)
        janela.bind("<Destroy>", self.encerrar_previa, add="+")
        self.inicio()

    def configurar_estilos(self, janela):
        """Centraliza a identidade visual sem exigir temas ou recursos externos."""
        estilo = ttk.Style(janela)
        estilo.theme_use("clam")
        estilo.configure("TFrame", background=FUNDO)
        estilo.configure("Header.TFrame", background=SUPERFICIE)
        estilo.configure("Card.TFrame", background=SUPERFICIE, bordercolor=BORDA,
                         relief="solid", borderwidth=1)
        estilo.configure("Surface.TFrame", background=SUPERFICIE)
        estilo.configure("Soft.TFrame", background=PRIMARIO_CLARO)
        estilo.configure("TLabel", background=FUNDO, foreground=TEXTO,
                         font=("Segoe UI", 11))
        estilo.configure("Header.TLabel", background=SUPERFICIE, foreground=TEXTO)
        estilo.configure("Brand.TLabel", background=SUPERFICIE, foreground=PRIMARIO,
                         font=("Segoe UI", 16, "bold"))
        estilo.configure("Offline.TLabel", background=PRIMARIO_CLARO, foreground=PRIMARIO_ESCURO,
                         font=("Segoe UI", 9, "bold"), padding=(10, 6))
        estilo.configure("Title.TLabel", foreground=TEXTO, font=("Segoe UI", 23, "bold"))
        estilo.configure("CardTitle.TLabel", background=SUPERFICIE, foreground=TEXTO,
                         font=("Segoe UI", 15, "bold"))
        estilo.configure("Group.TLabel", background=SUPERFICIE, foreground=TEXTO,
                         font=("Segoe UI", 12, "bold"))
        estilo.configure("Field.TLabel", background=SUPERFICIE, foreground=TEXTO,
                         font=("Segoe UI", 11, "bold"))
        estilo.configure("Hint.TLabel", foreground=DISCRETO, font=("Segoe UI", 10))
        estilo.configure("CardHint.TLabel", background=SUPERFICIE, foreground=DISCRETO,
                         font=("Segoe UI", 10))
        estilo.configure("Soft.TLabel", background=PRIMARIO_CLARO, foreground=PRIMARIO_ESCURO,
                         font=("Segoe UI", 10))
        estilo.configure("Eyebrow.TLabel", background=SUPERFICIE, foreground=PRIMARIO,
                         font=("Segoe UI", 9, "bold"))
        estilo.configure("Error.TLabel", foreground=ERRO, font=("Segoe UI", 10))
        estilo.configure("CardError.TLabel", background=SUPERFICIE, foreground=ERRO,
                         font=("Segoe UI", 10))
        estilo.configure("Pending.TLabel", foreground=PRIMARIO_ESCURO,
                         font=("Segoe UI", 10, "bold"))
        estilo.configure("Step.TLabel", background="#E7EDF0", foreground=DISCRETO,
                         font=("Segoe UI", 9), padding=(4, 7))
        estilo.configure("CurrentStep.TLabel", background=PRIMARIO, foreground="white",
                         font=("Segoe UI", 9, "bold"), padding=(4, 7))
        estilo.configure("DoneStep.TLabel", background=PRIMARIO_CLARO, foreground=PRIMARIO_ESCURO,
                         font=("Segoe UI", 9, "bold"), padding=(4, 7))
        estilo.configure("TButton", font=("Segoe UI", 10), padding=(14, 10),
                         background="#E7EDF0", foreground=TEXTO, bordercolor=BORDA,
                         focusthickness=2, focuscolor=PRIMARIO)
        estilo.map("TButton", background=[("active", "#D8E5E9"), ("focus", "#D8E5E9")],
                   foreground=[("disabled", "#87979F")])
        estilo.configure("Primary.TButton", foreground="white", background=PRIMARIO,
                         bordercolor=PRIMARIO, font=("Segoe UI", 10, "bold"), padding=(18, 11))
        estilo.map("Primary.TButton",
                   background=[("active", PRIMARIO_ESCURO), ("focus", PRIMARIO_ESCURO),
                               ("disabled", "#91AEB5")],
                   foreground=[("disabled", "#EDF3F4")])
        estilo.configure("Secondary.TButton", background=SUPERFICIE, foreground=PRIMARIO,
                         bordercolor=BORDA)
        estilo.map("Secondary.TButton", background=[("active", PRIMARIO_CLARO), ("focus", PRIMARIO_CLARO)])
        estilo.configure("PreviewNav.TButton", padding=(8, 4), font=("Segoe UI", 11, "bold"))
        estilo.configure("Vaga.TCheckbutton", background=SUPERFICIE, foreground=TEXTO)
        estilo.configure("Danger.TButton", background=SUPERFICIE, foreground=ERRO,
                         bordercolor="#E4C7C7")
        estilo.map("Danger.TButton", background=[("active", "#F9EAEA"), ("focus", "#F9EAEA")])
        estilo.configure("TEntry", padding=9, font=("Segoe UI", 11), fieldbackground=SUPERFICIE,
                         foreground=TEXTO, bordercolor=BORDA, lightcolor=BORDA, darkcolor=BORDA)
        estilo.map("TEntry", bordercolor=[("focus", PRIMARIO)],
                   lightcolor=[("focus", PRIMARIO)], darkcolor=[("focus", PRIMARIO)])
        estilo.configure("TCombobox", padding=4, bordercolor=BORDA)
        estilo.map("TCombobox", fieldbackground=[("readonly", SUPERFICIE)],
                   foreground=[("readonly", TEXTO)], selectbackground=[("readonly", PRIMARIO_CLARO)],
                   selectforeground=[("readonly", TEXTO)])
        estilo.configure("Treeview", rowheight=36, font=("Segoe UI", 10),
                         background=SUPERFICIE, fieldbackground=SUPERFICIE,
                         foreground=TEXTO, bordercolor=BORDA, borderwidth=1)
        estilo.configure("Treeview.Heading", font=("Segoe UI", 10, "bold"),
                         background="#E7EDF0", foreground=TEXTO, padding=(8, 8))
        estilo.map("Treeview", background=[("selected", PRIMARIO)],
                   foreground=[("selected", "white")])
        estilo.configure("TSeparator", background=BORDA)
        estilo.configure("TProgressbar", troughcolor="#DFE8EB", background=PRIMARIO,
                         bordercolor="#DFE8EB", lightcolor=PRIMARIO, darkcolor=PRIMARIO)

    def executar(self, acao):
        try:
            return acao()
        except Exception as erro:
            messagebox.showerror("Não foi possível concluir", str(erro), parent=self.janela)
            return None

    def limpar(self):
        for widget in self.janela.winfo_children():
            widget.destroy()
        self.campos = {}
        cabecalho = ttk.Frame(self.janela, style="Header.TFrame", padding=(26, 13))
        cabecalho.pack(fill="x")
        marca = ttk.Frame(cabecalho, style="Header.TFrame")
        marca.pack(side="left")
        ttk.Label(marca, text="Currículo Solidário", style="Brand.TLabel").pack(anchor="w")
        ttk.Label(cabecalho, text="●  OFFLINE  ·  DADOS LOCAIS",
                  style="Offline.TLabel").pack(side="right", padx=(16, 0))
        ttk.Separator(self.janela).pack(fill="x")
        self.base = ttk.Frame(self.janela, padding=(26, 22, 26, 18))
        self.base.pack(fill="both", expand=True)

    def titulo(self, texto, ajuda):
        ttk.Label(self.base, text=texto, style="Title.TLabel", wraplength=850).pack(anchor="w")
        ttk.Label(self.base, text=ajuda, style="Hint.TLabel", wraplength=620).pack(anchor="w", pady=(6, 16))

    def inicio(self):
        self.pessoa = None
        self.reiniciar_modelo()
        self.limpar()
        corpo, vincular_rolagem = self.area_rolavel()

        destaque = ttk.Frame(corpo, style="Card.TFrame", padding=26)
        destaque.pack(fill="x", pady=(0, 16))
        ttk.Label(destaque, text="COMEÇAR UM ATENDIMENTO", style="Eyebrow.TLabel").pack(anchor="w")
        ttk.Label(destaque, text="Cada trajetória tem valor.", style="Title.TLabel",
                  background=SUPERFICIE, wraplength=560).pack(anchor="w", pady=(9, 6))
        ttk.Label(destaque,
                  text="Monte um currículo junto com a pessoa atendida. São seis etapas simples, e somente o nome é obrigatório.",
                  style="CardHint.TLabel", wraplength=580).pack(anchor="w", pady=(0, 18))
        novo = ttk.Button(destaque, text="Novo currículo", style="Primary.TButton", command=self.novo)
        novo.pack(anchor="w")
        novo.focus_set()

        ttk.Label(corpo, text="Ou continue de onde parou", style="Group.TLabel",
                  background=FUNDO).pack(anchor="w", pady=(4, 10))
        acoes = ttk.Frame(corpo)
        acoes.pack(fill="x")
        for coluna in (0, 1):
            acoes.columnconfigure(coluna, weight=1, uniform="acoes")

        busca = ttk.Frame(acoes, style="Card.TFrame", padding=20)
        busca.grid(row=0, column=0, sticky="nsew", padx=(0, 8))
        ttk.Label(busca, text="Retomar atendimento", style="CardTitle.TLabel").pack(anchor="w")
        ttk.Label(busca, text="Encontre um cadastro salvo para revisar, editar ou gerar o PDF.",
                  style="CardHint.TLabel", wraplength=250).pack(anchor="w", pady=(6, 16))
        ttk.Button(busca, text="Buscar cadastro", style="Secondary.TButton",
                   command=self.consulta).pack(anchor="w")

        seguranca = ttk.Frame(acoes, style="Card.TFrame", padding=20)
        seguranca.grid(row=0, column=1, sticky="nsew", padx=(8, 0))
        ttk.Label(seguranca, text="Proteger os cadastros", style="CardTitle.TLabel").pack(anchor="w")
        ttk.Label(seguranca, text="Faça cópias de segurança, restaure uma base ou importe cadastros antigos.",
                  style="CardHint.TLabel", wraplength=250).pack(anchor="w", pady=(6, 16))
        ttk.Button(seguranca, text="Dados e cópias de segurança", style="Secondary.TButton",
                   command=self.dados).pack(anchor="w")

        def ajustar_cartoes(evento):
            duas_colunas = evento.width >= 2 * (max(busca.winfo_reqwidth(), seguranca.winfo_reqwidth()) + 8)
            busca.grid_configure(columnspan=1 if duas_colunas else 2, padx=(0, 8) if duas_colunas else 0)
            seguranca.grid_configure(
                row=0 if duas_colunas else 1, column=1 if duas_colunas else 0,
                columnspan=1 if duas_colunas else 2, padx=(8, 0) if duas_colunas else 0,
                pady=0 if duas_colunas else (8, 0),
            )

        acoes.bind("<Configure>", ajustar_cartoes)

        privacidade = ttk.Frame(corpo, style="Soft.TFrame", padding=14)
        privacidade.pack(fill="x", pady=(16, 0))
        ttk.Label(privacidade,
                  text="Sem internet e sem obrigação de informar documentos, foto ou endereço fixo. Revise tudo com a pessoa antes de compartilhar.",
                  style="Soft.TLabel", wraplength=600).pack(anchor="w")
        vincular_rolagem()

    def novo(self):
        self.pessoa = Candidato()
        self.original = asdict(self.pessoa)
        self.mensagem = ""
        self.pdf_pronto = None
        self.reiniciar_modelo()
        self.editando_revisao = False
        self.etapa = 0
        self.formulario()

    def recolher(self):
        if self.pessoa:
            for chave, widget in self.campos.items():
                valor = widget.get("1.0", "end-1c") if isinstance(widget, tk.Text) else widget.get()
                setattr(self.pessoa, chave, valor.strip())

    def sair_cadastro(self):
        self.recolher()
        if self.pessoa and asdict(self.pessoa) != self.original:
            if not messagebox.askyesno("Sair sem salvar?", "Há alterações não salvas. Deseja sair e descartá-las?", parent=self.janela):
                return False
        return True

    def fechar(self):
        if self.sair_cadastro():
            self.janela.destroy()

    def voltar_inicio(self):
        if self.sair_cadastro():
            self.inicio()

    def area_rolavel(self, estilo="TFrame", padding=(0, 0, 16, 12), pai=None):
        recipiente = ttk.Frame(self.base if pai is None else pai)
        recipiente.pack(fill="both", expand=True)
        canvas = tk.Canvas(recipiente, bg=FUNDO, highlightthickness=0)
        barra = ttk.Scrollbar(recipiente, orient="vertical", command=canvas.yview)
        barra.pack(side="right", fill="y")
        canvas.pack(side="left", fill="both", expand=True)
        canvas.configure(yscrollcommand=barra.set)
        conteudo = ttk.Frame(canvas, style=estilo, padding=padding)
        item = canvas.create_window((0, 0), window=conteudo, anchor="nw")
        conteudo.bind("<Configure>", lambda e: canvas.configure(scrollregion=canvas.bbox("all")))
        canvas.bind("<Configure>", lambda e: canvas.itemconfigure(item, width=e.width))
        def rolar(evento):
            if evento.widget.winfo_class() == "Text":
                inicio, fim = evento.widget.yview()
                if (evento.delta > 0 and inicio > 0) or (evento.delta < 0 and fim < 1):
                    return
            canvas.yview_scroll(int(-evento.delta / 120), "units")
            return "break"

        def revelar(evento):
            widget = evento.widget
            if not str(widget).startswith(str(conteudo) + "."):
                return
            topo = widget.winfo_rooty() - conteudo.winfo_rooty()
            inicio = canvas.canvasy(0)
            altura = canvas.winfo_height()
            if topo < inicio:
                canvas.yview_moveto(topo / max(1, conteudo.winfo_height()))
            elif topo + min(widget.winfo_height(), altura) > inicio + altura:
                canvas.yview_moveto(max(0, topo - 12) / max(1, conteudo.winfo_height()))

        def vincular(widget):
            if isinstance(widget, ttk.Label):
                widget.configure(takefocus=False)
            widget.bind("<MouseWheel>", rolar, add="+")
            widget.bind("<FocusIn>", revelar, add="+")
            for filho in widget.winfo_children():
                vincular(filho)

        canvas.bind("<MouseWheel>", rolar)
        return conteudo, lambda: vincular(conteudo)

    def formulario(self):
        self.limpar()
        revisao = self.etapa == len(ETAPAS)
        if revisao:
            cabecalho = ttk.Frame(self.base)
            cabecalho.pack(fill="x", pady=(0, 12))
            ttk.Label(cabecalho, text="Revisão do currículo", style="Title.TLabel").pack(side="left")
            self.status = ttk.Label(cabecalho, style="Hint.TLabel", wraplength=230, justify="right")
            self.status.pack(side="right")
        else:
            titulo, ajuda, campos = ETAPAS[self.etapa]
            self.titulo(titulo, ajuda)
            self.montar_etapas()
        acoes = ttk.Frame(self.base)
        acoes.pack(side="bottom", fill="x", pady=(14, 0))
        ttk.Button(acoes, text="Sair", width=0, style="Secondary.TButton", command=self.voltar_inicio).pack(side="left")
        if self.etapa and not self.editando_revisao:
            ttk.Button(acoes, text="← Voltar", width=0, style="Secondary.TButton",
                       command=lambda: self.mudar(-1)).pack(side="left", padx=8)
        if revisao:
            ttk.Button(acoes, text="Salvar e gerar PDF", style="Primary.TButton", command=self.exportar).pack(side="right")
        else:
            texto = "Voltar à revisão" if self.editando_revisao else "Continuar →"
            ttk.Button(acoes, text=texto, style="Primary.TButton", command=lambda: self.mudar(1)).pack(side="right")
        ttk.Button(acoes, text="Salvar cadastro", style="Secondary.TButton",
                   command=self.salvar).pack(side="right", padx=8)
        if not revisao:
            self.status = ttk.Label(self.base, style="Hint.TLabel", wraplength=620)
            self.status.pack(side="bottom", anchor="w", pady=(5, 0))
        self.atualizar_status()
        if revisao:
            self.montar_revisao()
            return
        corpo, vincular_rolagem = self.area_rolavel(estilo="Card.TFrame", padding=(22, 18, 22, 20))
        self.erros = {}
        for chave, rotulo, dica, altura in campos:
            if chave == "experiencias":
                ttk.Button(corpo, text="Iniciar entrevista guiada", style="Primary.TButton",
                           command=self.entrevista_guiada).pack(anchor="w", pady=(0, 8))
                ttk.Button(corpo, text="Configurar preenchimento", style="Secondary.TButton",
                           command=self.configurar_experiencias).pack(anchor="w")
                modo = "Com presets" if self.usar_presets else "Personalizado"
                ttk.Label(corpo, text=f"Modo: {modo}", style="CardHint.TLabel").pack(anchor="w", pady=(4, 6))
                if self.usar_presets:
                    ttk.Button(corpo, text="Adicionar experiência por preset", style="Secondary.TButton",
                               command=lambda: self.experiencia_assistida(presetado=True)).pack(anchor="w")
            ttk.Label(corpo, text=rotulo, style="Field.TLabel").pack(anchor="w", pady=(10, 4))
            ttk.Label(corpo, text=dica, style="CardHint.TLabel", wraplength=580).pack(anchor="w", pady=(0, 7))
            if altura == 1:
                entrada = ttk.Entry(corpo, font=("Segoe UI", 12))
                entrada.insert(0, getattr(self.pessoa, chave))
            else:
                entrada = tk.Text(corpo, height=altura, wrap="word", font=("Segoe UI", 11),
                    bg=SUPERFICIE, fg=TEXTO, insertbackground=TEXTO, selectbackground=PRIMARIO_CLARO,
                    relief="solid", bd=1, padx=10, pady=9, undo=True,
                    highlightthickness=2, highlightbackground=BORDA, highlightcolor=PRIMARIO)
                entrada.insert("1.0", getattr(self.pessoa, chave))
                entrada.bind("<Tab>", lambda e: (e.widget.tk_focusNext().focus_set(), "break")[1])
                entrada.bind("<Shift-Tab>", lambda e: (e.widget.tk_focusPrev().focus_set(), "break")[1])
            entrada.pack(fill="x", pady=(0, 6))
            self.campos[chave] = entrada
            erro = ttk.Label(corpo, style="CardError.TLabel", wraplength=580)
            self.erros[chave] = erro
            self.montar_sugestoes(corpo, chave, entrada)
            for evento in ("<KeyRelease>", "<<Paste>>", "<<Cut>>", "<<Undo>>", "<<Redo>>"):
                entrada.bind(evento, lambda e: self.janela.after_idle(self.alterou), add="+")
            if chave == "experiencias" and not self.usar_presets:
                ttk.Button(corpo, text="+ Adicionar experiência com ajuda", style="Secondary.TButton",
                           command=self.experiencia_assistida).pack(anchor="w", pady=10)
        if "experiencias" in self.campos:
            vincular_rolagem()
            corpo.winfo_children()[0].focus_set()
            return
        next(iter(self.campos.values())).focus_set()
        vincular_rolagem()

    def montar_etapas(self):
        total = len(NOMES_ETAPAS)
        progresso = ttk.Frame(self.base)
        progresso.pack(fill="x", pady=(0, 12))
        ttk.Label(progresso, text=f"ETAPA {self.etapa + 1} DE {total}", style="Hint.TLabel").pack(side="left")
        ttk.Label(progresso, text=NOMES_ETAPAS[self.etapa], style="Hint.TLabel").pack(side="right")
        etapas = ttk.Frame(self.base)
        etapas.pack(fill="x", pady=(0, 16))
        indicadores = []
        for indice, rotulo in enumerate(ROTULOS_ETAPAS):
            etapas.columnconfigure(indice, weight=1, uniform="etapas")
            if indice == self.etapa:
                estilo = "CurrentStep.TLabel"
                texto = f"{indice + 1}  {rotulo}"
            elif indice < self.etapa:
                estilo = "DoneStep.TLabel"
                texto = f"✓  {rotulo}"
            else:
                estilo = "Step.TLabel"
                texto = f"{indice + 1}  {rotulo}"
            indicador = ttk.Label(etapas, text=texto, style=estilo, anchor="center")
            indicador.grid(row=0, column=indice, sticky="nsew", padx=(0, 4 if indice < total - 1 else 0))
            marcacao = "✓" if indice < self.etapa else str(indice + 1)
            indicadores.append((indicador, texto, marcacao, indicador.winfo_reqwidth()))

        largura_minima = max(largura for _, _, _, largura in indicadores) * total + 4 * (total - 1)

        def ajustar_etapas(evento):
            for indicador, texto, marcacao, _ in indicadores:
                indicador.configure(text=texto if evento.width >= largura_minima else marcacao)

        etapas.bind("<Configure>", ajustar_etapas)

    def montar_sugestoes(self, corpo, chave, entrada):
        if chave == "objetivo":
            opcoes = tuple(CARGOS)
        elif chave == "competencias":
            habilidades = habilidades_do_cargo(self.pessoa.objetivo)
            opcoes = tuple(dict.fromkeys((*habilidades, *SUGESTOES_GERAIS[chave])))
        elif chave in SUGESTOES_GERAIS:
            opcoes = SUGESTOES_GERAIS[chave]
        else:
            return

        linha = ttk.Frame(corpo, style="Surface.TFrame")
        linha.pack(before=entrada, fill="x", pady=(0, 6))
        escolha = ttk.Combobox(linha, state="readonly", values=opcoes, width=20, font=("Segoe UI", 10))
        escolha.set("Escolher cargo sugerido" if chave == "objetivo" else "Escolher sugestão")
        escolha.pack(side="left", fill="x", expand=True, padx=(0, 8))
        botao = ttk.Button(linha, text="Usar cargo" if chave == "objetivo" else "Adicionar sugestão",
                           style="Secondary.TButton",
                           command=lambda: self.aplicar_sugestao(chave, escolha.get()))
        botao.pack(side="right")
        botao.state(["disabled"])
        escolha.bind("<<ComboboxSelected>>", lambda e: botao.state(["!disabled"]))

    def aplicar_sugestao(self, chave, texto):
        self.recolher()
        anterior = getattr(self.pessoa, chave)
        if chave in {"competencias", "cursos", "idiomas"}:
            if texto.casefold() in {linha.strip().casefold() for linha in anterior.splitlines()}:
                return
            texto = "\n".join(filter(None, (anterior, texto)))
        elif anterior and anterior != texto:
            if not messagebox.askyesno("Substituir texto?", "Aplicar a sugestão no lugar do texto deste campo?",
                                        parent=self.janela):
                return
        entrada = self.campos[chave]
        entrada.delete("1.0", "end")
        entrada.insert("1.0", texto)
        self.alterou()

    def montar_revisao(self):
        from concurrent.futures import ThreadPoolExecutor
        from interface_previa import PreviaA4

        if self.executor_previa is None:
            self.executor_previa = ThreadPoolExecutor(max_workers=1, thread_name_prefix="previa-a4")

        configuracoes = ttk.Frame(self.base)
        configuracoes.pack(fill="x", pady=(0, 8))
        modelos = ttk.Frame(configuracoes)
        modelos.grid(row=0, column=0, sticky="w")
        ttk.Label(modelos, text="Modelo de PDF", style="Hint.TLabel").pack(side="left", padx=(0, 7))
        escolha = ttk.Combobox(modelos, values=MODELOS_PDF, state="readonly", width=12)
        escolha.set(self.modelo_pdf)
        escolha.pack(side="left")
        escolha.bind("<<ComboboxSelected>>", lambda e: self.trocar_modelo(escolha.get()))
        if self.modelo_pdf == "Com foto":
            rotulo_foto = "Trocar foto" if self.nome_foto else "Selecionar foto"
            ttk.Button(modelos, text=rotulo_foto, style="PreviewNav.TButton",
                       command=self.selecionar_foto).pack(side="left", padx=(7, 0))

        versoes = ttk.Frame(configuracoes)
        versoes.grid(row=0, column=1, sticky="w", padx=(12, 0))
        chaves = (None, *self.versoes_vaga)
        rotulos = ("Currículo geral", *(f"Vaga · {versao.cargo}" for versao in self.versoes_vaga.values()))
        seletor = ttk.Combobox(versoes, values=rotulos, state="readonly", width=18)
        seletor.current(chaves.index(self.versao_atual))
        seletor.pack(side="left", padx=(0, 7))
        if len(chaves) == 1:
            seletor.state(["disabled"])
        seletor.bind("<<ComboboxSelected>>", lambda e: self.trocar_versao(chaves[seletor.current()]))
        ttk.Button(versoes, text="Adaptar para vaga", style="PreviewNav.TButton",
                   command=self.abrir_editor_vaga).pack(side="left")

        def ajustar_configuracoes(evento):
            na_mesma_linha = evento.width >= modelos.winfo_reqwidth() + versoes.winfo_reqwidth() + 12
            versoes.grid_configure(row=0 if na_mesma_linha else 1, column=1 if na_mesma_linha else 0,
                                   padx=(12, 0) if na_mesma_linha else 0, pady=0 if na_mesma_linha else (5, 0))

        configuracoes.bind("<Configure>", ajustar_configuracoes)
        abas = ttk.Frame(self.base)
        painel = ttk.Frame(self.base)
        painel.pack(fill="both", expand=True)
        painel.rowconfigure(0, weight=1)

        dados = ttk.Frame(painel)
        corpo, vincular_rolagem = self.area_rolavel("Card.TFrame", (14, 12, 14, 16), pai=dados)
        candidato = self.pessoa_para_pdf()
        previa = PreviaA4(painel, self.executor_previa, replace(candidato), self.modelo_pdf, self.foto)
        self.montar_dados_revisao(corpo, candidato, escolha)
        vincular_rolagem()

        def ajustar_painel(_evento=None):
            lado_a_lado = painel.winfo_width() >= 860
            painel.columnconfigure(0, weight=1, uniform="revisao")
            painel.columnconfigure(1, weight=1 if lado_a_lado else 0, uniform="revisao" if lado_a_lado else "")
            if lado_a_lado:
                abas.pack_forget()
                dados.grid(row=0, column=0, sticky="nsew", padx=(0, 8))
                previa.grid(row=0, column=1, sticky="nsew")
            else:
                if not abas.winfo_manager():
                    abas.pack(fill="x", before=painel, pady=(0, 7))
                aba_dados.configure(style="Secondary.TButton" if self.aba_previa else "PreviewNav.TButton")
                aba_pdf.configure(style="PreviewNav.TButton" if self.aba_previa else "Secondary.TButton")
                visivel, oculto = (previa, dados) if self.aba_previa else (dados, previa)
                oculto.grid_remove()
                visivel.grid(row=0, column=0, sticky="nsew", padx=0)
            if lado_a_lado or self.aba_previa:
                previa.mostrar()

        def abrir_aba(mostrar_pdf):
            self.aba_previa = mostrar_pdf
            ajustar_painel()

        aba_dados = ttk.Button(abas, text="Dados do currículo", command=lambda: abrir_aba(False))
        aba_dados.pack(side="left", padx=(0, 6))
        aba_pdf = ttk.Button(abas, text="Prévia A4", command=lambda: abrir_aba(True))
        aba_pdf.pack(side="left")
        painel.bind("<Configure>", ajustar_painel)

    def montar_dados_revisao(self, corpo, candidato, primeiro_botao):
        if self.pdf_pronto:
            arquivo = self.pdf_pronto
            acoes = ttk.Frame(corpo, style="Soft.TFrame", padding=14)
            acoes.pack(fill="x", pady=(0, 16))
            ttk.Label(acoes, text="PDF pronto para conferir ou imprimir",
                      style="Soft.TLabel", font=("Segoe UI", 10, "bold")).pack(anchor="w", pady=(0, 10))
            primeiro_botao = ttk.Button(acoes, text="Abrir PDF", style="Primary.TButton",
                                        command=lambda: self.abrir_arquivo(arquivo))
            primeiro_botao.pack(side="left")
            ttk.Button(acoes, text="Abrir pasta", style="Secondary.TButton",
                       command=lambda: self.abrir_arquivo(arquivo.parent)).pack(side="left", padx=8)
        largura = 350
        if self.versao_atual is not None:
            ttk.Label(corpo, text=f"PDF para {candidato.objetivo}", style="CardTitle.TLabel",
                      wraplength=largura).pack(anchor="w", pady=(0, 8))
            ttk.Label(corpo, text="Para trocar os itens desta versão, use Adaptar para vaga.",
                      style="CardHint.TLabel", wraplength=largura).pack(anchor="w", pady=(0, 8))
        contatos = [candidato.nome or "Nome pendente"]
        for chave, rotulo in (("cidade", "Cidade"), ("telefone", "Telefone"), ("email", "E-mail"),
                              ("contato_referencia", "Contato de referência")):
            valor = getattr(candidato, chave)
            if valor:
                contatos.append(f"{rotulo}: {valor}")
        grupos = [("Nome e contatos no PDF", "\n".join(contatos), 0)]
        grupos.extend((rotulo, valor, ETAPA_POR_CAMPO[chave]) for chave, rotulo, valor in candidato.secoes_curriculo())
        sem_contato = not any((candidato.telefone, candidato.email, candidato.contato_referencia))
        textos_edicao = {"Nome e contatos no PDF": "Editar contatos",
                         "Perfil profissional": "Editar objetivo", "Cursos e certificações": "Editar cursos"}
        for rotulo, valor, etapa in grupos:
            linha = ttk.Frame(corpo, style="Surface.TFrame")
            linha.pack(fill="x", pady=(8, 5))
            linha.columnconfigure(0, weight=1)
            titulo = ttk.Label(linha, text=rotulo, style="Group.TLabel")
            titulo.grid(row=0, column=0, sticky="w")
            texto_botao = textos_edicao.get(rotulo, f"Editar {rotulo.lower()}")
            botao = ttk.Button(linha, text=texto_botao, style="PreviewNav.TButton",
                               command=lambda indice=etapa: self.editar_revisao(indice))
            botao.grid(row=0, column=1, sticky="e")

            def ajustar_linha(evento, titulo=titulo, botao=botao):
                juntos = evento.width >= titulo.winfo_reqwidth() + botao.winfo_reqwidth() + 8
                botao.grid_configure(row=0 if juntos else 1, column=1 if juntos else 0,
                                     sticky="e" if juntos else "w", pady=0 if juntos else (3, 0))

            linha.bind("<Configure>", ajustar_linha)
            ttk.Label(corpo, text=valor or "Em branco · não aparece no PDF",
                      style="TLabel" if valor else "CardHint.TLabel", background=SUPERFICIE,
                      wraplength=largura, justify="left").pack(anchor="w", pady=(0, 10))
            if etapa == 0 and sem_contato:
                ttk.Label(corpo, text="Como a empresa pode retornar? Inclua um contato direto ou uma referência autorizada.",
                          style="CardError.TLabel", wraplength=largura).pack(anchor="w", pady=(0, 8))
            if etapa == ETAPA_POR_CAMPO["objetivo"]:
                ttk.Label(corpo, text="Gerado a partir do objetivo, das experiências, das habilidades e dos cursos registrados.",
                          style="CardHint.TLabel", wraplength=largura).pack(anchor="w", pady=(0, 8))
            ttk.Separator(corpo).pack(fill="x")
        primeiro_botao.focus_set()

    def reiniciar_modelo(self):
        self.modelo_pdf = MODELOS_PDF[0]
        self.foto = None
        self.nome_foto = ""
        self.aba_previa = False
        self.versao_atual = None
        self.versoes_vaga = {}

    def encerrar_previa(self, evento):
        if evento.widget is self.janela and self.executor_previa is not None:
            self.executor_previa.shutdown(wait=False, cancel_futures=True)

    def abrir_editor_vaga(self):
        from interface_vaga import editar_vaga
        editar_vaga(self)

    def aplicar_versao(self, versao):
        chave = versao.cargo.casefold()
        self.versoes_vaga[chave] = versao
        self.trocar_versao(chave)

    def trocar_versao(self, chave):
        self.versao_atual = chave
        self.pdf_pronto = None
        self.mensagem = ""
        self.formulario()

    def pessoa_para_pdf(self):
        versao = self.versoes_vaga.get(self.versao_atual)
        return versao.aplicar(self.pessoa) if versao else self.pessoa

    def trocar_modelo(self, modelo):
        self.modelo_pdf = modelo
        self.pdf_pronto = None
        self.mensagem = ""
        self.formulario()

    def selecionar_foto(self):
        origem = filedialog.askopenfilename(
            parent=self.janela, title="Selecionar foto para o currículo",
            filetypes=[("Fotos JPG e PNG", "*.jpg *.jpeg *.png")],
        )
        if not origem:
            return
        from curriculo import preparar_foto
        foto = self.executar(lambda: preparar_foto(origem))
        if foto is not None:
            self.foto = foto
            self.nome_foto = Path(origem).name
            self.pdf_pronto = None
            self.mensagem = ""
            self.formulario()

    def editar_revisao(self, etapa):
        self.editando_revisao = True
        self.etapa = etapa
        self.formulario()

    def atualizar_status(self):
        sujo = asdict(self.pessoa) != self.original
        self.status.configure(text="Alterações pendentes" if sujo else self.mensagem,
                              style="Pending.TLabel" if sujo else "Hint.TLabel")

    def alterou(self):
        if not self.pessoa or not self.campos:
            return
        self.recolher()
        for erro in self.erros.values():
            erro.pack_forget()
        if asdict(self.pessoa) != self.original:
            self.pdf_pronto = None
        self.atualizar_status()

    def entrevista_guiada(self):
        janela = tk.Toplevel(self.janela)
        janela.title("Entrevista guiada")
        janela.geometry("620x590")
        janela.minsize(470, 430)
        janela.transient(self.janela)
        janela.grab_set()
        janela.bind("<Escape>", lambda _e: janela.destroy())
        estrutura = ttk.Frame(janela, padding=18)
        estrutura.pack(fill="both", expand=True)
        acoes = ttk.Frame(estrutura)
        acoes.pack(side="bottom", fill="x", pady=(10, 0))
        corpo, vincular_rolagem = self.area_rolavel(padding=(0, 0, 10, 0), pai=estrutura)
        ttk.Label(corpo, text="Conte como era o trabalho", style="Title.TLabel", wraplength=420).pack(anchor="w")
        ttk.Label(corpo, text="Pergunte uma tarefa de cada vez. Campos opcionais podem ficar em branco.",
                  style="Hint.TLabel", wraplength=420).pack(anchor="w", pady=(4, 11))

        respostas = []
        for pergunta, exemplo in (
            ("Qual era a atividade? *", "Ex.: Coleta e triagem de recicláveis"),
            ("O que você fazia? *", "Ex.: Eu separava papelão e plástico"),
            ("Que materiais ou ferramentas usava?", "Ex.: Luvas e sacos separados · opcional"),
            ("Para que servia essa tarefa?", "Ex.: Encaminhar os materiais à reciclagem · opcional"),
        ):
            ttk.Label(corpo, text=pergunta, wraplength=400).pack(anchor="w", pady=(0, 3))
            campo = ttk.Entry(corpo)
            campo.pack(fill="x")
            respostas.append(campo)
            ttk.Label(corpo, text=exemplo, style="Hint.TLabel", wraplength=420).pack(anchor="w", pady=(2, 9))
        atividade, acao, materiais, finalidade = respostas
        erro = ttk.Label(corpo, style="Error.TLabel", wraplength=420)
        tarefas = tk.Text(corpo, height=4, wrap="word", font=("Segoe UI", 11), padx=8, pady=7, undo=True)
        tarefas.bind("<Tab>", lambda e: (e.widget.tk_focusNext().focus_set(), "break")[1])
        tarefas.bind("<Shift-Tab>", lambda e: (e.widget.tk_focusPrev().focus_set(), "break")[1])

        def montar():
            try:
                frase = frase_da_entrevista(acao.get(), materiais.get(), finalidade.get())
            except ValueError as aviso:
                erro.configure(text=str(aviso))
                acao.focus_set()
                return
            erro.configure(text="")
            texto = tarefas.get("1.0", "end-1c").strip()
            if frase not in texto.splitlines():
                tarefas.insert("end", ("\n" if texto else "") + frase)
            tarefas.focus_set()

        ttk.Button(corpo, text="Montar frase", style="Secondary.TButton", command=montar).pack(anchor="w")
        erro.pack(anchor="w", pady=(2, 2))
        ttk.Label(corpo, text="Tarefas para o currículo", wraplength=420).pack(anchor="w", pady=(2, 4))
        ttk.Label(corpo, text="Leia e edite as frases com a pessoa antes de adicionar.",
                  style="Hint.TLabel", wraplength=420).pack(anchor="w", pady=(0, 5))
        tarefas.pack(fill="x")

        def confirmar():
            texto = tarefas.get("1.0", "end-1c").strip()
            try:
                if not texto:
                    raise ValueError("Monte uma frase ou escreva uma tarefa antes de adicionar.")
                experiencia = formatar_experiencia(atividade.get(), "", "", texto)
            except ValueError as aviso:
                erro.configure(text=str(aviso))
                (atividade if not atividade.get().strip() else tarefas).focus_set()
                return
            self.adicionar_experiencia(janela, experiencia)

        ttk.Button(acoes, text="Cancelar", style="Secondary.TButton", command=janela.destroy).pack(side="left")
        ttk.Button(acoes, text="Adicionar ao currículo", style="Primary.TButton", command=confirmar).pack(side="right")
        vincular_rolagem()
        atividade.focus_set()

    def adicionar_experiencia(self, janela, texto):
        campo = self.campos["experiencias"]
        separador = "\n\n" if campo.get("1.0", "end-1c").strip() else ""
        campo.insert("end", separador + texto)
        janela.destroy()
        campo.focus_set()
        self.alterou()

    def configurar_experiencias(self):
        janela = tk.Toplevel(self.janela)
        janela.title("Configurar preenchimento")
        janela.transient(self.janela)
        janela.grab_set()
        janela.bind("<Escape>", lambda e: janela.destroy())
        corpo = ttk.Frame(janela, padding=20)
        corpo.pack(fill="both", expand=True)
        ttk.Label(corpo, text="Como preencher as experiências?", style="Title.TLabel").pack(anchor="w")
        modo = tk.BooleanVar(janela, value=self.usar_presets)
        livre = ttk.Radiobutton(corpo, text="Personalizado", variable=modo, value=False)
        livre.pack(anchor="w", pady=(12, 4))
        ttk.Label(corpo, text="Escreva livremente ou use o assistente com campos em branco.",
                  wraplength=510).pack(anchor="w")
        ttk.Radiobutton(corpo, text="Com presets", variable=modo, value=True).pack(anchor="w", pady=(12, 4))
        ttk.Label(corpo, text="Comece por uma função, ajuste o período e inclua somente as tarefas que a pessoa realizou.",
                  wraplength=510).pack(anchor="w")

        def aplicar():
            self.recolher()
            self.usar_presets = modo.get()
            janela.destroy()
            self.formulario()

        ttk.Button(corpo, text="Aplicar", style="Primary.TButton", command=aplicar).pack(anchor="e", pady=(16, 0))
        livre.focus_set()

    def experiencia_assistida(self, presetado=False):
        janela = tk.Toplevel(self.janela)
        janela.title("Adicionar uma experiência")
        janela.geometry("640x590" if presetado else "620x510")
        janela.minsize(520, 450)
        janela.configure(bg=FUNDO)
        janela.transient(self.janela)
        janela.grab_set()
        janela.bind("<Escape>", lambda e: janela.destroy())
        estrutura = ttk.Frame(janela, padding=24)
        estrutura.pack(fill="both", expand=True)
        if presetado:
            acoes = ttk.Frame(estrutura)
            acoes.pack(side="bottom", fill="x", pady=(12, 0))
            corpo, vincular_rolagem = self.area_rolavel(padding=(0, 0, 12, 0), pai=estrutura)
        else:
            corpo = estrutura
        ttk.Label(corpo, text="Uma experiência de cada vez", style="Title.TLabel",
                  font=("Segoe UI", 19, "bold")).pack(anchor="w")
        ajuda = ("Escolha um setor. Converse sobre as tarefas feitas, os materiais usados e o que a pessoa aprendeu."
                 if presetado else "Bicos, cuidado e apoio comunitário também contam. Registre as tarefas confirmadas pela pessoa.")
        ttk.Label(corpo, text=ajuda,
                  style="Hint.TLabel", wraplength=540).pack(anchor="w", pady=(5, 12))
        if presetado:
            linha = ttk.Frame(corpo)
            linha.pack(fill="x")
            ttk.Label(linha, text="Setor").pack(side="left", padx=(0, 8))
            preset = ttk.Combobox(linha, values=tuple(PRESETS), state="readonly", width=24, font=("Segoe UI", 10))
            preset.set("Escolha um setor")
            preset.pack(side="left", fill="x", expand=True)
            detalhes = ttk.Frame(corpo)
            detalhes.pack(fill="x", pady=(8, 0))
            detalhes.columnconfigure((0, 1), weight=1, uniform="detalhes")
        entradas = []
        rotulos = ("Atividade realizada *", "Organização (opcional)") if presetado else (
            "Que atividade realizou? *", "Empresa, ONG ou grupo (opcional)", "Quando? (ex.: jul/2022 - atual)",
        )
        for coluna, rotulo in enumerate(rotulos):
            if presetado:
                ttk.Label(detalhes, text=rotulo).grid(row=0, column=coluna, sticky="w", pady=(0, 4))
                entrada = ttk.Entry(detalhes, font=("Segoe UI", 12))
                entrada.grid(row=1, column=coluna, sticky="ew", padx=(0, 8) if coluna == 0 else 0)
            else:
                ttk.Label(corpo, text=rotulo).pack(anchor="w", pady=(8, 4))
                entrada = ttk.Entry(corpo, font=("Segoe UI", 12))
                entrada.pack(fill="x")
            entradas.append(entrada)
        if presetado:
            linha_contexto = ttk.Frame(corpo)
            linha_contexto.pack(fill="x", pady=(8, 0))
            ttk.Label(linha_contexto, text="Contexto no currículo (opcional)").pack(side="left", padx=(0, 8))
            contexto = ttk.Combobox(linha_contexto, values=("", *CONTEXTOS), state="readonly",
                                    width=18, font=("Segoe UI", 10))
            contexto.pack(side="left", fill="x", expand=True)
            ttk.Label(corpo, text="Informe a empresa, ONG ou grupo com autorização. Organização e datas são opcionais.",
                      style="Hint.TLabel", wraplength=520).pack(anchor="w", pady=(5, 0))
            periodo_selecionado = self.seletor_periodo(corpo)
        ttk.Label(corpo, text="Tarefas confirmadas pela pessoa (uma por linha)").pack(anchor="w", pady=(14, 4))
        if presetado:
            ttk.Label(corpo, text="Adapte os exemplos. Quais materiais, ferramentas ou etapas faziam parte do trabalho?",
                      style="Hint.TLabel", wraplength=520).pack(anchor="w", pady=(0, 5))
        tarefas = tk.Text(corpo, height=5, wrap="word", font=("Segoe UI", 11),
                          bg=SUPERFICIE, fg=TEXTO, insertbackground=TEXTO,
                          relief="solid", bd=1, padx=10, pady=8,
                          highlightthickness=2, highlightbackground=BORDA, highlightcolor=PRIMARIO)
        if presetado:
            sugestao_anterior = ""

            def sugerir():
                if preset.get() not in PRESETS:
                    preset.focus_set()
                    return
                texto = "\n".join(PRESETS[preset.get()])
                atual = tarefas.get("1.0", "end-1c").strip()
                if atual == texto:
                    return
                if atual and not messagebox.askyesno(
                    "Substituir tarefas?", "Substituir o texto atual pelas sugestões da função?", parent=janela,
                ):
                    return
                tarefas.delete("1.0", "end")
                tarefas.insert("1.0", texto)

            def selecionar_preset(evento):
                nonlocal sugestao_anterior
                atual = tarefas.get("1.0", "end-1c").strip()
                texto = "\n".join(PRESETS[preset.get()])
                entradas[0].delete(0, "end")
                entradas[0].insert(0, preset.get())
                if not atual or atual == sugestao_anterior:
                    tarefas.delete("1.0", "end")
                    tarefas.insert("1.0", texto)
                sugestao_anterior = texto

            preset.bind("<<ComboboxSelected>>", selecionar_preset)
            ttk.Button(corpo, text="Usar sugestões de tarefas", style="Secondary.TButton",
                       command=sugerir).pack(anchor="w", pady=(0, 4))
        tarefas.pack(fill="both", expand=True)
        if not presetado:
            acoes = ttk.Frame(corpo)
            acoes.pack(before=tarefas, side="bottom", fill="x", pady=(12, 0))
        tarefas.bind("<Tab>", lambda e: (e.widget.tk_focusNext().focus_set(), "break")[1])
        tarefas.bind("<Shift-Tab>", lambda e: (e.widget.tk_focusPrev().focus_set(), "break")[1])
        def adicionar():
            try:
                periodo = periodo_selecionado() if presetado else entradas[2].get()
                texto = formatar_experiencia(entradas[0].get(), entradas[1].get(), periodo,
                                             tarefas.get("1.0", "end-1c"),
                                             contexto=contexto.get() if presetado else "")
            except ValueError as erro:
                messagebox.showwarning("Confira a experiência", str(erro), parent=janela)
                return
            self.adicionar_experiencia(janela, texto)
        ttk.Button(acoes, text="Cancelar", style="Secondary.TButton",
                   command=janela.destroy).pack(side="left")
        ttk.Button(acoes, text="Adicionar ao currículo", style="Primary.TButton",
                   command=adicionar).pack(side="right")
        if presetado:
            vincular_rolagem()
        (preset if presetado else entradas[0]).focus_set()

    def seletor_periodo(self, corpo):
        periodo = ttk.Frame(corpo)
        periodo.pack(fill="x", pady=(8, 0))
        ttk.Label(periodo, text="Período (mês e ano opcionais)").grid(row=0, column=0, columnspan=3, sticky="w")
        anos = ("", *(str(ano) for ano in range(date.today().year, 1929, -1)))
        datas = []
        for linha, texto in enumerate(("De", "Até"), start=1):
            ttk.Label(periodo, text=texto).grid(row=linha, column=0, sticky="w", padx=(0, 8))
            mes = ttk.Combobox(periodo, values=("", *MESES), state="readonly", width=11)
            ano = ttk.Combobox(periodo, values=anos, state="readonly", width=6)
            mes.grid(row=linha, column=1, padx=(0, 6), pady=2)
            ano.grid(row=linha, column=2, pady=2)
            datas.append((mes, ano))
        atual = tk.BooleanVar(corpo)

        def atualizar_fim():
            for campo in datas[1]:
                campo.state(["disabled" if atual.get() else "!disabled"])

        ttk.Checkbutton(periodo, text="Atividade atual", variable=atual,
                        command=atualizar_fim).grid(row=2, column=3, padx=(12, 0), sticky="w")
        (mes_inicio, ano_inicio), (mes_fim, ano_fim) = datas
        return lambda: formatar_periodo(ano_inicio.get(), mes_inicio.get(), ano_fim.get(), mes_fim.get(), atual.get())

    def mudar(self, deslocamento):
        self.recolher()
        if deslocamento > 0 and not self.validar_campos(self.campos):
            return
        if self.editando_revisao:
            self.editando_revisao = False
            self.etapa = len(ETAPAS)
            self.formulario()
            return
        self.etapa += deslocamento
        self.formulario()

    def validar_campos(self, campos):
        for chave in campos:
            try:
                self.pessoa.validar_campo(chave, getattr(self.pessoa, chave))
            except ValueError as erro:
                etapa = ETAPA_POR_CAMPO[chave]
                if etapa != self.etapa:
                    self.editando_revisao = self.etapa == len(ETAPAS)
                    self.etapa = etapa
                    self.formulario()
                entrada = self.campos[chave]
                rotulo = self.erros[chave]
                rotulo.configure(text=str(erro))
                rotulo.pack(after=entrada, anchor="w", pady=(0, 6))
                entrada.focus_set()
                return False
        return True

    def salvar(self):
        self.recolher()
        if not self.validar_campos(ETAPA_POR_CAMPO):
            return False
        alterado = asdict(self.pessoa) != self.original
        if self.executar(lambda: self.repo.salvar(self.pessoa, original=self.original)) is None:
            return False
        if alterado:
            self.pdf_pronto = None
        self.avisar_backup()
        self.original = asdict(self.pessoa)
        self.mensagem = "Cadastro salvo. Você pode retomá-lo pela busca."
        self.atualizar_status()
        return True

    def exportar(self):
        self.recolher()
        if not self.validar_campos(ETAPA_POR_CAMPO):
            return
        if self.modelo_pdf == "Com foto" and not self.foto:
            messagebox.showwarning("Selecione uma foto", "Use Selecionar foto ou escolha outro modelo de currículo.",
                                   parent=self.janela)
            return
        candidato = self.pessoa_para_pdf()
        nome = "Curriculo.pdf"
        if self.versao_atual is not None:
            cargo = re.sub(r'[<>:"/\\|?*\x00-\x1f]', "-", candidato.objetivo).strip(" .")[:80]
            if cargo:
                nome = f"Curriculo - {cargo}.pdf"
        destino = filedialog.asksaveasfilename(
            parent=self.janela, title="Salvar currículo em PDF", defaultextension=".pdf",
            initialfile=nome, filetypes=[("PDF", "*.pdf")],
        )
        if not destino:
            return
        arquivo = Path(destino)
        if arquivo.suffix.lower() != ".pdf" or arquivo.resolve().suffix.lower() != ".pdf":
            messagebox.showerror("Escolha um arquivo PDF", "Use um destino com a extensão .pdf.", parent=self.janela)
            return
        if not self.salvar():
            return
        try:
            from curriculo import gerar_curriculo
            gerar_curriculo(candidato, arquivo, self.modelo_pdf, self.foto)
        except Exception:
            self.mensagem = "Cadastro salvo. PDF pendente. Escolha Salvar e gerar PDF para tentar novamente."
            self.atualizar_status()
            return
        self.pdf_pronto = arquivo
        self.mensagem = f"PDF salvo em {arquivo.name}."
        self.formulario()

    def abrir_arquivo(self, caminho):
        self.executar(lambda: os.startfile(caminho))

    def avisar_backup(self):
        if self.repo.aviso_backup:
            messagebox.showwarning(
                "Atualização salva",
                f"A cópia automática não foi atualizada. A planilha anterior está em:\n{self.repo.aviso_backup}",
                parent=self.janela,
            )

    def consulta(self):
        self.pessoa = None
        self.limpar()
        self.titulo("Continuar um atendimento", "Busque pelo nome e selecione um cadastro para revisar ou gerar o currículo.")
        painel = ttk.Frame(self.base, style="Card.TFrame", padding=20)
        painel.pack(fill="both", expand=True)
        ttk.Label(painel, text="Nome da pessoa", style="Field.TLabel").pack(anchor="w")
        linha_busca = ttk.Frame(painel, style="Surface.TFrame")
        linha_busca.pack(fill="x", pady=(6, 10))
        pesquisa = ttk.Entry(linha_busca, font=("Segoe UI", 11))
        pesquisa.pack(side="left", fill="x", expand=True, padx=(0, 10))
        ttk.Button(linha_busca, text="Buscar", style="Secondary.TButton", command=lambda: buscar()).pack(side="right")
        situacao = ttk.Label(painel, style="CardHint.TLabel", wraplength=580)
        situacao.pack(anchor="w")
        area_lista = ttk.Frame(painel, style="Surface.TFrame")
        lista = ttk.Treeview(area_lista, columns=("nome", "cidade"), show="headings", selectmode="browse")
        lista.heading("nome", text="Nome")
        lista.heading("cidade", text="Cidade")
        lista.column("nome", width=360, minwidth=180)
        lista.column("cidade", width=220, minwidth=130)
        barra = ttk.Scrollbar(area_lista, orient="vertical", command=lista.yview)
        lista.configure(yscrollcommand=barra.set)
        barra.pack(side="right", fill="y")
        lista.pack(side="left", fill="both", expand=True)
        lista.tag_configure("alternada", background="#F3F7F9")
        pessoas = {}

        def buscar(*args):
            lista.delete(*lista.get_children())
            pessoas.clear()
            selecao()
            try:
                resultado = self.repo.listar(pesquisa.get().strip())
            except ValueError as erro:
                situacao.configure(text=str(erro), style="CardError.TLabel")
                recuperar.pack(after=situacao, anchor="w", pady=(4, 0))
                return
            recuperar.pack_forget()
            if resultado:
                texto = f"{len(resultado)} cadastro(s). Selecione um resultado para abrir."
            elif pesquisa.get().strip():
                texto = "Nenhum resultado. Confira o nome ou limpe a busca."
            else:
                texto = "Ainda não há cadastros. Volte ao início para criar um currículo."
            situacao.configure(text=texto, style="CardHint.TLabel")
            for indice, p in enumerate(resultado):
                pessoas[p.id] = p
                lista.insert("", "end", iid=p.id, values=(p.nome, p.cidade),
                             tags=("alternada",) if indice % 2 else ())
            if resultado:
                lista.focus(resultado[0].id)
                lista.selection_set(resultado[0].id)
                selecao()

        def abrir(*args):
            if lista.selection():
                self.pessoa = pessoas[lista.selection()[0]]
                self.original = asdict(self.pessoa)
                self.mensagem = "Cadastro salvo."
                self.editando_revisao = False
                self.pdf_pronto = None
                self.reiniciar_modelo()
                self.etapa = 0
                self.formulario()

        def excluir():
            if lista.selection() and messagebox.askyesno("Excluir cadastro?", "Excluir a pessoa selecionada? A cópia de segurança anterior e os PDFs já exportados podem continuar contendo seus dados.", parent=self.janela):
                def acao():
                    selecionado = pessoas[lista.selection()[0]]
                    self.repo.excluir(selecionado.id, original=asdict(selecionado))
                    self.avisar_backup()
                    buscar()
                self.executar(acao)

        def selecao(*args):
            estado = "!disabled" if lista.selection() else "disabled"
            abrir_botao.state([estado])
            excluir_botao.state([estado])

        pesquisa.bind("<Return>", buscar)
        lista.bind("<Double-1>", lambda e: abrir() if lista.identify_row(e.y) else None)
        lista.bind("<Return>", abrir)
        lista.bind("<<TreeviewSelect>>", selecao)
        botoes = ttk.Frame(painel, style="Surface.TFrame")
        botoes.pack(fill="x", side="bottom")
        ttk.Button(botoes, text="Início", style="Secondary.TButton", command=self.inicio).pack(side="left")
        excluir_botao = ttk.Button(botoes, text="Excluir cadastro", style="Danger.TButton", command=excluir)
        excluir_botao.pack(side="left", padx=8)
        abrir_botao = ttk.Button(botoes, text="Abrir cadastro", style="Primary.TButton", command=abrir)
        abrir_botao.pack(side="right")
        recuperar = ttk.Button(painel, text="Dados e cópias", style="Secondary.TButton", command=self.dados)
        area_lista.pack(fill="both", expand=True, pady=10)
        buscar()
        pesquisa.focus_set()

    def dados(self):
        self.limpar()
        self.titulo("Dados e cópias de segurança", "Os cadastros ficam neste computador. Guarde uma cópia em local protegido.")
        ttk.Button(self.base, text="Voltar ao início", style="Secondary.TButton",
                   command=self.inicio).pack(side="bottom", anchor="w", pady=(12, 0))
        corpo, vincular_rolagem = self.area_rolavel(estilo="Card.TFrame", padding=22)
        ttk.Label(corpo, text="Armazenamento local", style="CardTitle.TLabel").pack(anchor="w")
        ttk.Label(corpo, text=str(self.repo.caminho), style="CardHint.TLabel",
                  wraplength=580).pack(anchor="w", pady=(6, 12))
        ttk.Label(corpo,
                  text="Feche a planilha no Excel antes de salvar. A cópia automática guarda a versão anterior. Use uma pasta protegida para planilhas e PDFs.",
                  style="CardHint.TLabel", wraplength=580).pack(anchor="w", pady=(0, 16))
        ttk.Separator(corpo).pack(fill="x", pady=(0, 6))

        def copiar():
            if not self.repo.caminho.exists():
                messagebox.showinfo("Sem cadastros", "Salve um cadastro primeiro.", parent=self.janela)
                return
            destino = filedialog.asksaveasfilename(parent=self.janela, defaultextension=".xlsx", initialfile="Copia_cadastros.xlsx", filetypes=[("Excel", "*.xlsx")])
            if destino and self.executar(lambda: self.repo.copiar(destino)):
                resultado.configure(text="Cópia de segurança salva.")

        def restaurar():
            origem = filedialog.askopenfilename(parent=self.janela, title="Selecionar cópia de segurança", initialdir=self.repo.caminho.parent, filetypes=[("Excel", "*.xlsx")])
            if origem and messagebox.askyesno("Restaurar esta cópia?", "A cópia selecionada passará a ser a base usada pelo aplicativo. A planilha atual será guardada em um arquivo separado.", parent=self.janela):
                def acao():
                    preservada = self.repo.restaurar(origem)
                    texto = "Cópia restaurada. Volte à busca para consultar os cadastros."
                    if preservada:
                        texto += f"\nA base anterior foi guardada em {preservada.name}."
                    resultado.configure(text=texto)
                self.executar(acao)

        def importar():
            origem = filedialog.askopenfilename(parent=self.janela, title="Selecionar base antiga", filetypes=[("SQLite", "*.db")])
            if origem and messagebox.askyesno("Importar cadastros antigos?", "A importação preserva o arquivo original. CPF, nascimento e endereço completo não serão copiados. Revise os contatos e informe a cidade depois.", parent=self.janela):
                total = self.executar(lambda: self.repo.importar_sqlite(origem))
                if total is not None:
                    messagebox.showinfo("Importação concluída", f"{total} cadastro(s) importado(s).", parent=self.janela)

        operacoes = [
            ("Salvar cópia de segurança", "Guarde uma cópia periódica em um local protegido.", copiar),
            ("Restaurar cópia", "Valide uma cópia escolhida e preserve a base atual antes de substituí-la.", restaurar),
            ("Importar cadastros da versão antiga", "Traga os dados compatíveis de uma base .db sem alterar o arquivo original.", importar),
        ]
        for indice, (rotulo, descricao, comando) in enumerate(operacoes):
            ttk.Label(corpo, text=rotulo, style="Group.TLabel").pack(anchor="w", pady=(12, 3))
            ttk.Label(corpo, text=descricao, style="CardHint.TLabel",
                      wraplength=580).pack(anchor="w", pady=(0, 8))
            ttk.Button(corpo, text=rotulo, style="Secondary.TButton",
                       command=comando).pack(anchor="w")
            if indice < len(operacoes) - 1:
                ttk.Separator(corpo).pack(fill="x", pady=(14, 0))
        resultado = ttk.Label(corpo, style="CardHint.TLabel", wraplength=580)
        resultado.pack(anchor="w", pady=(14, 0))
        vincular_rolagem()


def tela_inicial(janela):
    return Aplicacao(janela)
