import os
import re
from jinja2 import Environment, FileSystemLoader
from weasyprint import HTML
import banco

# ==========================================
# CONFIGURAÇÕES
# ==========================================

PASTA_MODELOS = "modelos"
PASTA_CURRICULOS = "curriculos"
NOME_MODELO = "modelo_curriculo.html"

# ==========================================
# PREPARAÇÃO DAS PASTAS
# ==========================================

def criar_pasta_curriculos():
    """
    Cria a pasta onde os currículos em PDF serão armazenados,
    caso ela ainda não exista.
    """
    if not os.path.exists(PASTA_CURRICULOS):
        os.makedirs(PASTA_CURRICULOS)

# ==========================================
# LIMPAR NOME DO ARQUIVO
# ==========================================

def limpar_nome_arquivo(nome):
    """
    Remove caracteres que podem causar problemas
    no nome do arquivo PDF.
    """
    nome = nome.strip()
    nome = re.sub(r'[<>:"/\\|?*]', '', nome)
    nome = nome.replace(" ", "_")
    return nome

# ==========================================
# GERAR CURRÍCULO
# ==========================================

def gerar_curriculo(id_candidato):
    """
    Busca os dados do candidato no banco,
    preenche o modelo HTML e gera o currículo em PDF.

    Retorna:
        caminho do PDF gerado
    """

    candidato = banco.buscar_candidato(id_candidato)

    if not candidato:
        print("Candidato não encontrado.")
        return None

    # Organiza os dados retornados
    nome = candidato[0]
    cpf = candidato[1]
    data_nascimento = candidato[2]
    telefone = candidato[3]
    email = candidato[4]
    endereco = candidato[5]
    formacao = candidato[6]
    cursos = candidato[7]
    competencias = candidato[8]
    experiencias = candidato[9]

    # Configura o Jinja2
    ambiente = Environment(loader=FileSystemLoader(PASTA_MODELOS))
    modelo = ambiente.get_template(NOME_MODELO)

    # Dados enviados para o HTML (agora com cpf e data_nascimento)
    html = modelo.render(
        nome=nome,
        cpf=cpf,
        data_nascimento=data_nascimento,
        telefone=telefone,
        email=email,
        endereco=endereco,
        objetivo="",
        resumo="",
        formacao=formacao,
        cursos=cursos,
        competencias=competencias,
        experiencias=experiencias
    )

    # Cria pasta dos currículos
    criar_pasta_curriculos()

    # Define nome do PDF
    nome_arquivo = limpar_nome_arquivo(nome)
    nome_pdf = f"Curriculo_{nome_arquivo}.pdf"
    caminho_pdf = os.path.join(PASTA_CURRICULOS, nome_pdf)

    # Converte HTML para PDF
    HTML(string=html, base_url=os.getcwd()).write_pdf(caminho_pdf)

    return caminho_pdf