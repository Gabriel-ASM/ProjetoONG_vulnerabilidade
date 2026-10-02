import tkinter as tk
from tkinter import messagebox

import banco


# =========================================================
# LIMPAR JANELA
# =========================================================

def limpar_janela(janela):

    for widget in janela.winfo_children():
        widget.destroy()


# =========================================================
# CONFIGURAR ROLAGEM COM MOUSE
# =========================================================

def configurar_rolagem(canvas):

    def rolar_mouse(event):

        canvas.yview_scroll(
            int(-1 * (event.delta / 120)),
            "units"
        )

    canvas.bind_all(
        "<MouseWheel>",
        rolar_mouse
    )


# =========================================================
# TELA INICIAL
# =========================================================

def tela_inicial(janela):

    limpar_janela(janela)

    titulo = tk.Label(
        janela,
        text="Sistema de Cadastro de Indivíduos",
        font=("Arial", 18, "bold")
    )

    titulo.pack(pady=40)

    botao_cadastrar = tk.Button(
        janela,
        text="Cadastrar novo indivíduo",
        command=lambda: tela_cadastro(janela),
        width=30,
        height=3
    )

    botao_cadastrar.pack(pady=15)

    botao_consultar = tk.Button(
        janela,
        text="Consultar banco de dados",
        command=lambda: tela_consulta(janela),
        width=30,
        height=3
    )

    botao_consultar.pack(pady=15)


# =========================================================
# TELA DE CADASTRO
# =========================================================

def tela_cadastro(janela):

    limpar_janela(janela)

    # =====================================================
    # CANVAS
    # =====================================================

    canvas = tk.Canvas(
        janela
    )

    canvas.pack(
        side="left",
        fill="both",
        expand=True
    )

    # =====================================================
    # BARRA DE ROLAGEM
    # =====================================================

    barra_rolagem = tk.Scrollbar(
        janela,
        orient="vertical",
        command=canvas.yview
    )

    barra_rolagem.pack(
        side="right",
        fill="y"
    )

    canvas.configure(
        yscrollcommand=barra_rolagem.set
    )

    # =====================================================
    # FRAME DO CONTEÚDO
    # =====================================================

    frame_conteudo = tk.Frame(
        canvas
    )

    janela_canvas = canvas.create_window(
        (0, 0),
        window=frame_conteudo,
        anchor="nw"
    )

    # =====================================================
    # ATUALIZAR ÁREA DE ROLAGEM
    # =====================================================

    def atualizar_scroll(event):

        canvas.configure(
            scrollregion=canvas.bbox("all")
        )

    frame_conteudo.bind(
        "<Configure>",
        atualizar_scroll
    )

    # =====================================================
    # AJUSTAR LARGURA DO FRAME
    # =====================================================

    def ajustar_largura(event):

        canvas.itemconfig(
            janela_canvas,
            width=event.width
        )

    canvas.bind(
        "<Configure>",
        ajustar_largura
    )

    # =====================================================
    # ROLAGEM COM MOUSE
    # =====================================================

    configurar_rolagem(
        canvas
    )

    # =====================================================
    # TÍTULO
    # =====================================================

    titulo = tk.Label(
        frame_conteudo,
        text="Cadastro de Indivíduo",
        font=("Arial", 18, "bold")
    )

    titulo.pack(
        pady=15
    )

    # =====================================================
    # FRAME DOS DADOS PESSOAIS
    # =====================================================

    frame_pessoal = tk.LabelFrame(
        frame_conteudo,
        text="Dados pessoais",
        padx=10,
        pady=10
    )

    frame_pessoal.pack(
        fill="x",
        padx=20,
        pady=5
    )

    # -----------------------------------------------------
    # NOME
    # -----------------------------------------------------

    tk.Label(
        frame_pessoal,
        text="Nome completo:"
    ).pack()

    entrada_nome = tk.Entry(
        frame_pessoal,
        width=55
    )

    entrada_nome.pack(
        pady=3
    )

    # -----------------------------------------------------
    # CPF
    # -----------------------------------------------------

    tk.Label(
        frame_pessoal,
        text="CPF:"
    ).pack()

    entrada_cpf = tk.Entry(
        frame_pessoal,
        width=55
    )

    entrada_cpf.pack(
        pady=3
    )

    # -----------------------------------------------------
    # DATA DE NASCIMENTO
    # -----------------------------------------------------

    tk.Label(
        frame_pessoal,
        text="Data de nascimento:"
    ).pack()

    entrada_data = tk.Entry(
        frame_pessoal,
        width=55
    )

    entrada_data.pack(
        pady=3
    )

    # -----------------------------------------------------
    # TELEFONE
    # -----------------------------------------------------

    tk.Label(
        frame_pessoal,
        text="Telefone:"
    ).pack()

    entrada_telefone = tk.Entry(
        frame_pessoal,
        width=55
    )

    entrada_telefone.pack(
        pady=3
    )

    # -----------------------------------------------------
    # EMAIL
    # -----------------------------------------------------

    tk.Label(
        frame_pessoal,
        text="E-mail:"
    ).pack()

    entrada_email = tk.Entry(
        frame_pessoal,
        width=55
    )

    entrada_email.pack(
        pady=3
    )

    # -----------------------------------------------------
    # ENDEREÇO
    # -----------------------------------------------------

    tk.Label(
        frame_pessoal,
        text="Endereço:"
    ).pack()

    entrada_endereco = tk.Entry(
        frame_pessoal,
        width=55
    )

    entrada_endereco.pack(
        pady=3
    )

    # =====================================================
    # FRAME PROFISSIONAL
    # =====================================================

    frame_profissional = tk.LabelFrame(
        frame_conteudo,
        text="Perfil profissional",
        padx=10,
        pady=10
    )

    frame_profissional.pack(
        fill="x",
        padx=20,
        pady=5
    )

    # -----------------------------------------------------
    # FORMAÇÃO ACADÊMICA
    # -----------------------------------------------------

    tk.Label(
        frame_profissional,
        text="Formação acadêmica:"
    ).pack()

    entrada_formacao = tk.Text(
        frame_profissional,
        width=55,
        height=3
    )

    entrada_formacao.pack(
        pady=3
    )

    # -----------------------------------------------------
    # CURSOS
    # -----------------------------------------------------

    tk.Label(
        frame_profissional,
        text="Cursos:"
    ).pack()

    entrada_cursos = tk.Text(
        frame_profissional,
        width=55,
        height=3
    )

    entrada_cursos.pack(
        pady=3
    )

    # -----------------------------------------------------
    # COMPETÊNCIAS
    # -----------------------------------------------------

    tk.Label(
        frame_profissional,
        text="Competências:"
    ).pack()

    entrada_competencias = tk.Text(
        frame_profissional,
        width=55,
        height=3
    )

    entrada_competencias.pack(
        pady=3
    )

    # -----------------------------------------------------
    # EXPERIÊNCIAS
    # -----------------------------------------------------

    tk.Label(
        frame_profissional,
        text="Experiências profissionais:"
    ).pack()

    entrada_experiencias = tk.Text(
        frame_profissional,
        width=55,
        height=5
    )

    entrada_experiencias.pack(
        pady=3
    )

    # =====================================================
    # SALVAR
    # =====================================================

    def salvar():

        nome = entrada_nome.get().strip()
        cpf = entrada_cpf.get().strip()
        data = entrada_data.get().strip()
        telefone = entrada_telefone.get().strip()
        email = entrada_email.get().strip()
        endereco = entrada_endereco.get().strip()

        formacao = entrada_formacao.get(
            "1.0",
            tk.END
        ).strip()

        cursos = entrada_cursos.get(
            "1.0",
            tk.END
        ).strip()

        competencias = entrada_competencias.get(
            "1.0",
            tk.END
        ).strip()

        experiencias = entrada_experiencias.get(
            "1.0",
            tk.END
        ).strip()

        # -------------------------------------------------
        # CAMPOS OBRIGATÓRIOS
        # -------------------------------------------------

        if (
            not nome
            or not cpf
            or not data
            or not telefone
            or not email
            or not endereco
        ):

            messagebox.showwarning(
                "Atenção",
                "Preencha todos os dados pessoais."
            )

            return

        # -------------------------------------------------
        # SALVAR NO BANCO
        # -------------------------------------------------

        banco.cadastrar_candidato(
            nome,
            cpf,
            data,
            telefone,
            email,
            endereco,
            formacao,
            cursos,
            competencias,
            experiencias
        )

        messagebox.showinfo(
            "Sucesso",
            "Indivíduo cadastrado com sucesso!"
        )

        # Remove a rolagem do mouse antes de voltar
        canvas.unbind_all(
            "<MouseWheel>"
        )

        tela_inicial(
            janela
        )

    # =====================================================
    # BOTÕES
    # =====================================================

    tk.Button(
        frame_conteudo,
        text="Salvar indivíduo",
        command=salvar,
        width=25,
        height=2
    ).pack(
        pady=10
    )

    tk.Button(
        frame_conteudo,
        text="Voltar",
        command=lambda: voltar_inicial(),
        width=15
    ).pack(
        pady=5
    )

    # =====================================================
    # VOLTAR
    # =====================================================

    def voltar_inicial():

        canvas.unbind_all(
            "<MouseWheel>"
        )

        tela_inicial(
            janela
        )


# =========================================================
# TELA DE CONSULTA
# =========================================================

def tela_consulta(janela):

    limpar_janela(janela)

    titulo = tk.Label(
        janela,
        text="Consulta ao Banco de Dados",
        font=("Arial", 18, "bold")
    )

    titulo.pack(
        pady=20
    )

    tk.Label(
        janela,
        text="Digite o nome do indivíduo:"
    ).pack()

    entrada_pesquisa = tk.Entry(
        janela,
        width=50
    )

    entrada_pesquisa.pack(
        pady=10
    )

    resultados = tk.Listbox(
        janela,
        width=60,
        height=12
    )

    resultados.pack(
        pady=15
    )

    ids_resultados = []

    # =====================================================
    # PESQUISAR
    # =====================================================

    def pesquisar():

        resultados.delete(
            0,
            tk.END
        )

        ids_resultados.clear()

        pesquisa = entrada_pesquisa.get().strip()

        candidatos = banco.pesquisar_candidatos(
            pesquisa
        )

        if not candidatos:

            resultados.insert(
                tk.END,
                "Nenhum indivíduo encontrado."
            )

            return

        for candidato in candidatos:

            ids_resultados.append(
                candidato[0]
            )

            resultados.insert(
                tk.END,
                candidato[1]
            )

    # =====================================================
    # ABRIR INDIVÍDUO
    # =====================================================

    def abrir_individuo(event):

        selecao = resultados.curselection()

        if not selecao:
            return

        indice = selecao[0]

        if indice >= len(ids_resultados):
            return

        id_candidato = ids_resultados[indice]

        abrir_dados_individuo(
            janela,
            id_candidato
        )

    tk.Button(
        janela,
        text="Pesquisar",
        command=pesquisar,
        width=20
    ).pack()

    resultados.bind(
        "<Double-Button-1>",
        abrir_individuo
    )

    tk.Button(
        janela,
        text="Voltar",
        command=lambda: tela_inicial(janela),
        width=15
    ).pack(
        pady=15
    )


# =========================================================
# VISUALIZAR INDIVÍDUO
# =========================================================

def abrir_dados_individuo(
    janela,
    id_candidato
):

    candidato = banco.buscar_candidato(
        id_candidato
    )

    if not candidato:

        messagebox.showerror(
            "Erro",
            "Indivíduo não encontrado."
        )

        return

    janela_dados = tk.Toplevel(
        janela
    )

    janela_dados.title(
        "Dados do indivíduo"
    )

    janela_dados.geometry(
        "600x700"
    )

    titulo = tk.Label(
        janela_dados,
        text="Informações do Indivíduo",
        font=("Arial", 18, "bold")
    )

    titulo.pack(
        pady=15
    )

    # -----------------------------------------------------
    # DADOS
    # -----------------------------------------------------

    campos = [
        ("Nome completo:", candidato[0]),
        ("CPF:", candidato[1]),
        ("Data de nascimento:", candidato[2]),
        ("Telefone:", candidato[3]),
        ("E-mail:", candidato[4]),
        ("Endereço:", candidato[5]),
        ("Formação acadêmica:", candidato[6]),
        ("Cursos:", candidato[7]),
        ("Competências:", candidato[8]),
        ("Experiências profissionais:", candidato[9])
    ]

    for titulo_campo, valor in campos:

        tk.Label(
            janela_dados,
            text=titulo_campo,
            font=("Arial", 10, "bold")
        ).pack()

        tk.Label(
            janela_dados,
            text=valor if valor else "Não informado",
            wraplength=500,
            justify="left"
        ).pack(
            pady=3
        )

    # -----------------------------------------------------
    # BOTÃO EDITAR
    # -----------------------------------------------------

    tk.Button(
        janela_dados,
        text="Editar indivíduo",
        width=20,
        command=lambda: editar_individuo(
            janela,
            id_candidato,
            janela_dados
        )
    ).pack(
        pady=15
    )

    # -----------------------------------------------------
    # BOTÃO EXCLUIR
    # -----------------------------------------------------

    tk.Button(
        janela_dados,
        text="Excluir indivíduo",
        width=20,
        command=lambda: excluir_individuo(
            id_candidato,
            janela_dados
        )
    ).pack()


# =========================================================
# EDITAR INDIVÍDUO
# =========================================================

def editar_individuo(
    janela,
    id_candidato,
    janela_anterior
):

    candidato = banco.buscar_candidato(
        id_candidato
    )

    if not candidato:
        return

    janela_anterior.destroy()

    janela_edicao = tk.Toplevel(
        janela
    )

    janela_edicao.title(
        "Editar indivíduo"
    )

    janela_edicao.geometry(
        "600x700"
    )

    # =====================================================
    # CANVAS
    # =====================================================

    canvas = tk.Canvas(
        janela_edicao
    )

    canvas.pack(
        side="left",
        fill="both",
        expand=True
    )

    # =====================================================
    # BARRA DE ROLAGEM
    # =====================================================

    barra_rolagem = tk.Scrollbar(
        janela_edicao,
        orient="vertical",
        command=canvas.yview
    )

    barra_rolagem.pack(
        side="right",
        fill="y"
    )

    canvas.configure(
        yscrollcommand=barra_rolagem.set
    )

    # =====================================================
    # FRAME DO CONTEÚDO
    # =====================================================

    frame_conteudo = tk.Frame(
        canvas
    )

    janela_canvas = canvas.create_window(
        (0, 0),
        window=frame_conteudo,
        anchor="nw"
    )

    # =====================================================
    # ATUALIZAR ÁREA DE ROLAGEM
    # =====================================================

    def atualizar_scroll(event):

        canvas.configure(
            scrollregion=canvas.bbox("all")
        )

    frame_conteudo.bind(
        "<Configure>",
        atualizar_scroll
    )

    # =====================================================
    # AJUSTAR LARGURA
    # =====================================================

    def ajustar_largura(event):

        canvas.itemconfig(
            janela_canvas,
            width=event.width
        )

    canvas.bind(
        "<Configure>",
        ajustar_largura
    )

    # =====================================================
    # ROLAGEM COM MOUSE
    # =====================================================

    configurar_rolagem(
        canvas
    )

    # =====================================================
    # TÍTULO
    # =====================================================

    tk.Label(
        frame_conteudo,
        text="Editar Informações",
        font=("Arial", 18, "bold")
    ).pack(
        pady=15
    )

    # =====================================================
    # CAMPOS PESSOAIS
    # =====================================================

    campos = []

    nomes = [
        "Nome completo:",
        "CPF:",
        "Data de nascimento:",
        "Telefone:",
        "E-mail:",
        "Endereço:"
    ]

    for i in range(6):

        tk.Label(
            frame_conteudo,
            text=nomes[i]
        ).pack()

        entrada = tk.Entry(
            frame_conteudo,
            width=55
        )

        entrada.pack(
            pady=3
        )

        entrada.insert(
            0,
            candidato[i]
        )

        campos.append(
            entrada
        )

    # =====================================================
    # CAMPOS DE TEXTO
    # =====================================================

    textos = [
        (
            "Formação acadêmica:",
            candidato[6],
            3
        ),
        (
            "Cursos:",
            candidato[7],
            3
        ),
        (
            "Competências:",
            candidato[8],
            3
        ),
        (
            "Experiências profissionais:",
            candidato[9],
            5
        )
    ]

    campos_texto = []

    for titulo_campo, valor, altura in textos:

        tk.Label(
            frame_conteudo,
            text=titulo_campo
        ).pack()

        entrada = tk.Text(
            frame_conteudo,
            width=55,
            height=altura
        )

        entrada.pack(
            pady=3
        )

        if valor:

            entrada.insert(
                "1.0",
                valor
            )

        campos_texto.append(
            entrada
        )

    # =====================================================
    # SALVAR ALTERAÇÕES
    # =====================================================

    def salvar_alteracoes():

        valores = []

        # -------------------------------------------------
        # CAMPOS NORMAIS
        # -------------------------------------------------

        for campo in campos:

            valor = campo.get().strip()

            if not valor:

                messagebox.showwarning(
                    "Atenção",
                    "Preencha todos os dados pessoais."
                )

                return

            valores.append(
                valor
            )

        # -------------------------------------------------
        # CAMPOS DE TEXTO
        # -------------------------------------------------

        valores_texto = []

        for campo in campos_texto:

            valores_texto.append(
                campo.get(
                    "1.0",
                    tk.END
                ).strip()
            )

        # -------------------------------------------------
        # ATUALIZAR BANCO
        # -------------------------------------------------

        banco.atualizar_candidato(
            id_candidato,
            valores[0],
            valores[1],
            valores[2],
            valores[3],
            valores[4],
            valores[5],
            valores_texto[0],
            valores_texto[1],
            valores_texto[2],
            valores_texto[3]
        )

        messagebox.showinfo(
            "Sucesso",
            "Dados atualizados com sucesso!"
        )

        # Remove a rolagem do mouse
        canvas.unbind_all(
            "<MouseWheel>"
        )

        janela_edicao.destroy()

        abrir_dados_individuo(
            janela,
            id_candidato
        )

    # =====================================================
    # CANCELAR
    # =====================================================

    def cancelar():

        canvas.unbind_all(
            "<MouseWheel>"
        )

        janela_edicao.destroy()

    # =====================================================
    # BOTÃO SALVAR
    # =====================================================

    tk.Button(
        frame_conteudo,
        text="Salvar alterações",
        command=salvar_alteracoes,
        width=25,
        height=2
    ).pack(
        pady=10
    )

    # =====================================================
    # BOTÃO CANCELAR
    # =====================================================

    tk.Button(
        frame_conteudo,
        text="Cancelar",
        command=cancelar,
        width=15
    ).pack(
        pady=5
    )


# =========================================================
# EXCLUIR INDIVÍDUO
# =========================================================

def excluir_individuo(
    id_candidato,
    janela_dados
):

    resposta = messagebox.askyesno(
        "Confirmar exclusão",
        "Tem certeza que deseja excluir este indivíduo?\n\n"
        "Essa ação não poderá ser desfeita."
    )

    if not resposta:
        return

    banco.excluir_candidato(
        id_candidato
    )

    janela_dados.destroy()

    messagebox.showinfo(
        "Sucesso",
        "Indivíduo excluído com sucesso!"
    )
