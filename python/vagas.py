"""Seleção local de experiências e habilidades para uma vaga."""
import re
import unicodedata
from dataclasses import dataclass, replace

from experiencias import blocos_experiencias, ler_experiencias


PALAVRAS = re.compile(r"[^\W\d_]+")
PALAVRAS_COMUNS = set("""
    aos aquelas aqueles algo alguma algum anos aquele aquela assim atividade candidato cargo
    com como companhia contra cada das demais desde dos durante ela elas ele eles empresa entre era essa esse
    esta estar este experiencia fazer feita feito faz foi foram hora isso isto mais menos mesma mesmo
    minha meu muito muita nao nos nossa nosso onde outra outro para pela pelas pelo pelos permite
    pois possui precisa previsto profissional qual quando que quem requisito responsavel sao seis
    sera ser seu seus sobre sua suas tambem tem tenha ter tipo toda todo uma uns usado vaga
""".split())


def _chave_palavra(palavra):
    valor = "".join(
        letra for letra in unicodedata.normalize("NFD", palavra.casefold())
        if not unicodedata.combining(letra)
    )
    if len(valor) >= 5:
        termina_em = {"oes": "ao", "ais": "al", "eis": "el", "ois": "ol"}
        if valor[-3:] in termina_em:
            return valor[:-3] + termina_em[valor[-3:]]
        return valor.removesuffix("s")
    return valor


def _palavras_relevantes(texto):
    for palavra in PALAVRAS.findall(texto):
        chave = _chave_palavra(palavra)
        if len(chave) >= 3 and chave not in PALAVRAS_COMUNS:
            yield chave, palavra


@dataclass(frozen=True)
class Sugestao:
    texto: str
    termos: tuple[str, ...]


@dataclass(frozen=True)
class VersaoVaga:
    cargo: str
    experiencias: tuple[str, ...]
    habilidades: tuple[str, ...]

    def aplicar(self, cadastro):
        experiencias = set(blocos_experiencias(cadastro.experiencias))
        habilidades = set(_linhas_habilidades(cadastro))
        return replace(
            cadastro, objetivo=self.cargo,
            experiencias="\n\n".join(texto for texto in self.experiencias if texto in experiencias),
            competencias="\n".join(texto for texto in self.habilidades if texto in habilidades),
        )


def _linhas_habilidades(cadastro):
    return (linha.strip() for linha in cadastro.competencias.splitlines() if linha.strip())


def comparar_com_vaga(cadastro, anuncio):
    anuncio_por_chave = dict(_palavras_relevantes(anuncio))

    def sugerir(texto, evidencia):
        encontrados = {
            chave: anuncio_por_chave[chave]
            for chave, _ in _palavras_relevantes(evidencia)
            if chave in anuncio_por_chave
        }
        return Sugestao(texto, tuple(encontrados.values()))

    experiencias = []
    for bloco, experiencia in zip(blocos_experiencias(cadastro.experiencias), ler_experiencias(cadastro.experiencias)):
        tarefas = " ".join(experiencia.linhas)
        experiencias.append(sugerir(bloco, f"{experiencia.atividade} {tarefas}"))
    habilidades = [sugerir(texto, texto) for texto in _linhas_habilidades(cadastro)]
    return tuple(sorted(itens, key=lambda item: -len(item.termos)) for itens in (experiencias, habilidades))
