"""Gera amostra fictícia para inspeção visual do PDF."""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from dominio import Candidato
from curriculo import gerar_curriculo

destino = Path(__file__).resolve().parents[1] / "output" / "pdf" / "curriculo_exemplo_legado.pdf"

gerar_curriculo(Candidato(nome="Pessoa Exemplo", cidade="São Paulo, SP",
    contato_referencia="Equipe da organização - telefone combinado no atendimento",
    objetivo="Auxiliar de cozinha ou serviços gerais.",
    formacao="Ensino fundamental incompleto\nEscola Exemplo - estudos interrompidos",
    experiencias="Ajudante de cozinha | Trabalho informal | 2023 a 2024\n- Apoio no preparo de alimentos e na organização de utensílios.\n- Limpeza da cozinha ao final do atendimento.\n\nServiços gerais | Trabalho por conta própria | Período aproximado\n- Organização de materiais e limpeza de espaços.",
    competencias="Organização de materiais\nTrabalho em equipe\nPreparo básico de alimentos",
    cursos="Boas práticas na cozinha - Organização Exemplo, 2024",
    idiomas="Português"), destino)
print(destino)
