"""Modelo compartilhado pelo cadastro, armazenamento e currículo."""
from dataclasses import dataclass, asdict
from textwrap import shorten

from experiencias import ler_experiencias

MODELOS_PDF = ("Clássico", "Estilizado", "Com foto")


@dataclass
class Candidato:
    id: str = ""
    nome: str = ""
    telefone: str = ""
    contato_referencia: str = ""
    email: str = ""
    cidade: str = ""
    objetivo: str = ""
    resumo: str = ""
    formacao: str = ""
    experiencias: str = ""
    competencias: str = ""
    cursos: str = ""
    idiomas: str = ""

    @property
    def perfil_profissional(self):
        objetivo = shorten(self.objetivo.strip().rstrip(".!?"), width=135, placeholder="…")
        habilidades = primeiras_linhas(self.competencias, 3)
        cursos = primeiras_linhas(self.cursos, 1)
        experiencia = next(ler_experiencias(self.experiencias), None)
        frases = []
        if experiencia and experiencia.atividade:
            atividade = minuscula_inicial(shorten(experiencia.atividade, width=95, placeholder="…"))
            organizacao = shorten(experiencia.organizacao, width=80, placeholder="…")
            local = f" ({organizacao})" if organizacao else ""
            frases.append(f"Experiência em {atividade}{local}.")
        elif experiencia and experiencia.linhas:
            relato = shorten(experiencia.linhas[0].strip(" -•."), width=95, placeholder="…")
            if relato:
                frases.append(f"Experiência registrada: {relato}.")
        if objetivo:
            oportunidade = f"Busco uma oportunidade como {minuscula_inicial(objetivo)}"
            if habilidades:
                oportunidade += f" para aplicar minhas habilidades em {enumerar(habilidades)}"
            frases.append(oportunidade + ".")
        elif habilidades:
            frases.append(f"Habilidades em {enumerar(habilidades)}.")
        if cursos:
            frases.append(f"Complemento meu perfil com o curso {cursos[0]}.")
        return " ".join(frases) or self.resumo.strip()

    def secoes_curriculo(self):
        for campo, rotulo in SECOES:
            yield campo, rotulo, self.perfil_profissional if campo == "objetivo" else getattr(self, campo)

    def validar(self):
        for campo, valor in asdict(self).items():
            self.validar_campo(campo, valor)

    @staticmethod
    def validar_campo(campo, valor):
        if campo == "nome" and not valor.strip():
            raise ValueError("Informe o nome que a pessoa deseja usar no currículo.")
        if len(valor) > 12000:
            raise ValueError("Use até 12.000 caracteres neste campo.")
        if any(ord(letra) < 32 and letra not in "\t\n\r" for letra in valor):
            raise ValueError("Remova os caracteres de controle deste campo.")
        if campo == "email" and valor and ("@" not in valor or "." not in valor.rsplit("@", 1)[-1]):
            raise ValueError("Confira o e-mail ou deixe esse campo em branco.")


SECOES = [("objetivo", "Perfil profissional"),
          ("formacao", "Escolaridade"), ("experiencias", "Experiências"),
          ("competencias", "Habilidades"), ("cursos", "Cursos e certificações"),
          ("idiomas", "Idiomas")]


def primeiras_linhas(texto, limite):
    linhas = [linha.strip(" -•.\t") for linha in texto.splitlines()]
    return [shorten(linha, width=100, placeholder="…") for linha in linhas if linha][:limite]


def minuscula_inicial(texto):
    if texto and texto.split()[0].istitle():
        return texto[0].lower() + texto[1:]
    return texto


def enumerar(itens):
    itens = [minuscula_inicial(item) for item in itens]
    if len(itens) <= 1:
        return "".join(itens)
    return ", ".join(itens[:-1]) + " e " + itens[-1]
