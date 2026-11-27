"""Textos sugeridos para o currículo, aplicados por escolha do atendente."""

CARGOS = {
    "Auxiliar de cozinha": ("Preparo de ingredientes", "Higienização de utensílios", "Organização da cozinha"),
    "Auxiliar de limpeza": ("Limpeza de ambientes", "Organização de materiais", "Separação de resíduos"),
    "Atendente de loja": ("Atendimento ao público", "Reposição de produtos", "Organização do espaço de vendas"),
    "Auxiliar de estoque": ("Conferência de mercadorias", "Separação de pedidos", "Organização de estoque"),
    "Ajudante de obras": ("Organização de ferramentas", "Preparação de materiais", "Limpeza do local de trabalho"),
    "Cuidador domiciliar": ("Acompanhamento em atividades diárias", "Organização da rotina", "Apoio no preparo de refeições"),
    "Auxiliar de produção": ("Montagem de produtos", "Embalagem e etiquetagem", "Conferência visual"),
    "Auxiliar de serviços gerais": ("Organização de ambientes", "Movimentação de materiais", "Apoio em rotinas de manutenção"),
    "Recepcionista": ("Recepção de visitantes", "Atendimento telefônico", "Organização de agendas"),
    "Auxiliar de jardinagem": ("Plantio de mudas", "Rega e cuidados com plantas", "Organização de ferramentas"),
}

SUGESTOES_GERAIS = {
    "formacao": (
        "Ensino fundamental incompleto", "Ensino fundamental cursando", "Ensino fundamental completo",
        "Ensino médio incompleto", "Ensino médio cursando", "Ensino médio completo",
        "Educação de Jovens e Adultos (EJA) cursando", "Educação de Jovens e Adultos (EJA) concluída",
        "Ensino técnico cursando", "Ensino técnico completo",
    ),
    "cursos": (
        "Informática básica", "Atendimento ao cliente", "Boas práticas na manipulação de alimentos",
        "Rotinas administrativas", "Introdução à logística", "Cuidados com pessoas idosas",
        "Introdução à jardinagem", "Organização e limpeza profissional",
    ),
    "competencias": ("Organização de materiais", "Trabalho em equipe", "Atendimento ao público"),
    "idiomas": tuple(
        f"{idioma} - {nivel}"
        for idioma in ("Inglês", "Espanhol", "Libras")
        for nivel in ("Básico", "Intermediário", "Avançado")
    ),
}


def habilidades_do_cargo(objetivo):
    objetivo = objetivo.strip().casefold()
    return next((habilidades for cargo, habilidades in CARGOS.items() if cargo.casefold() == objetivo), ())
