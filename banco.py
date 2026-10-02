import sqlite3


# =========================================================
# CONEXÃO COM O BANCO
# =========================================================

def conectar():
    return sqlite3.connect("candidatos.db")


# =========================================================
# CRIAR / ATUALIZAR BANCO
# =========================================================

def criar_banco():

    conexao = conectar()
    cursor = conexao.cursor()

    # Cria a tabela caso ela ainda não exista
    cursor.execute("""
        CREATE TABLE IF NOT EXISTS candidatos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            nome_completo TEXT NOT NULL,
            data_nascimento TEXT NOT NULL,
            telefone TEXT NOT NULL,
            email TEXT NOT NULL,
            endereco TEXT NOT NULL
        )
    """)

    # -----------------------------------------------------
    # Verifica as colunas existentes
    # -----------------------------------------------------

    cursor.execute("PRAGMA table_info(candidatos)")

    colunas = [
        coluna[1]
        for coluna in cursor.fetchall()
    ]

    # -----------------------------------------------------
    # Adiciona CPF
    # -----------------------------------------------------

    if "cpf" not in colunas:

        cursor.execute("""
            ALTER TABLE candidatos
            ADD COLUMN cpf TEXT
        """)

    # -----------------------------------------------------
    # Adiciona formação acadêmica
    # -----------------------------------------------------

    if "formacao_academica" not in colunas:

        cursor.execute("""
            ALTER TABLE candidatos
            ADD COLUMN formacao_academica TEXT
        """)

    # -----------------------------------------------------
    # Adiciona cursos
    # -----------------------------------------------------

    if "cursos" not in colunas:

        cursor.execute("""
            ALTER TABLE candidatos
            ADD COLUMN cursos TEXT
        """)

    # -----------------------------------------------------
    # Adiciona competências
    # -----------------------------------------------------

    if "competencias" not in colunas:

        cursor.execute("""
            ALTER TABLE candidatos
            ADD COLUMN competencias TEXT
        """)

    # -----------------------------------------------------
    # Adiciona experiências profissionais
    # -----------------------------------------------------

    if "experiencias_profissionais" not in colunas:

        cursor.execute("""
            ALTER TABLE candidatos
            ADD COLUMN experiencias_profissionais TEXT
        """)

    conexao.commit()
    conexao.close()


# =========================================================
# CADASTRAR CANDIDATO
# =========================================================

def cadastrar_candidato(
    nome,
    cpf,
    data_nascimento,
    telefone,
    email,
    endereco,
    formacao_academica,
    cursos,
    competencias,
    experiencias_profissionais
):

    conexao = conectar()
    cursor = conexao.cursor()

    cursor.execute("""
        INSERT INTO candidatos
        (
            nome_completo,
            cpf,
            data_nascimento,
            telefone,
            email,
            endereco,
            formacao_academica,
            cursos,
            competencias,
            experiencias_profissionais
        )
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    """, (
        nome,
        cpf,
        data_nascimento,
        telefone,
        email,
        endereco,
        formacao_academica,
        cursos,
        competencias,
        experiencias_profissionais
    ))

    conexao.commit()
    conexao.close()


# =========================================================
# PESQUISAR CANDIDATOS
# =========================================================

def pesquisar_candidatos(pesquisa):

    conexao = conectar()
    cursor = conexao.cursor()

    cursor.execute("""
        SELECT id, nome_completo
        FROM candidatos
        WHERE nome_completo LIKE ?
        ORDER BY nome_completo
    """, (
        "%" + pesquisa + "%",
    ))

    candidatos = cursor.fetchall()

    conexao.close()

    return candidatos


# =========================================================
# BUSCAR CANDIDATO
# =========================================================

def buscar_candidato(id_candidato):

    conexao = conectar()
    cursor = conexao.cursor()

    cursor.execute("""
        SELECT
            nome_completo,
            cpf,
            data_nascimento,
            telefone,
            email,
            endereco,
            formacao_academica,
            cursos,
            competencias,
            experiencias_profissionais
        FROM candidatos
        WHERE id = ?
    """, (
        id_candidato,
    ))

    candidato = cursor.fetchone()

    conexao.close()

    return candidato


# =========================================================
# ATUALIZAR CANDIDATO
# =========================================================

def atualizar_candidato(
    id_candidato,
    nome,
    cpf,
    data_nascimento,
    telefone,
    email,
    endereco,
    formacao_academica,
    cursos,
    competencias,
    experiencias_profissionais
):

    conexao = conectar()
    cursor = conexao.cursor()

    cursor.execute("""
        UPDATE candidatos
        SET
            nome_completo = ?,
            cpf = ?,
            data_nascimento = ?,
            telefone = ?,
            email = ?,
            endereco = ?,
            formacao_academica = ?,
            cursos = ?,
            competencias = ?,
            experiencias_profissionais = ?
        WHERE id = ?
    """, (
        nome,
        cpf,
        data_nascimento,
        telefone,
        email,
        endereco,
        formacao_academica,
        cursos,
        competencias,
        experiencias_profissionais,
        id_candidato
    ))

    conexao.commit()
    conexao.close()


# =========================================================
# EXCLUIR CANDIDATO
# =========================================================

def excluir_candidato(id_candidato):

    conexao = conectar()
    cursor = conexao.cursor()

    cursor.execute("""
        DELETE FROM candidatos
        WHERE id = ?
    """, (
        id_candidato,
    ))

    conexao.commit()
    conexao.close()