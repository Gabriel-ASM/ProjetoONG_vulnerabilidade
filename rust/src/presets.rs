pub const CARGOS: &[(&str, &[&str])] = &[
    (
        "Auxiliar de cozinha",
        &[
            "Preparo de ingredientes",
            "Higienização de utensílios",
            "Organização da cozinha",
            "Pré-preparo e porcionamento",
            "Apoio à distribuição de refeições",
        ],
    ),
    (
        "Auxiliar de limpeza",
        &[
            "Limpeza de ambientes",
            "Organização de materiais",
            "Separação de resíduos",
            "Higienização de superfícies e sanitários",
            "Reposição de insumos de higiene",
        ],
    ),
    (
        "Atendente de loja",
        &[
            "Atendimento ao público",
            "Reposição de produtos",
            "Organização do espaço de vendas",
            "Abastecimento de gôndolas",
            "Conferência de preços e validade",
        ],
    ),
    (
        "Auxiliar de estoque",
        &[
            "Conferência de mercadorias",
            "Separação de pedidos",
            "Organização de estoque",
            "Recebimento e expedição",
            "Contagem física de inventário",
        ],
    ),
    (
        "Ajudante de obras",
        &[
            "Organização de ferramentas",
            "Preparação de materiais",
            "Limpeza do local de trabalho",
            "Apoio à preparação da frente de trabalho",
            "Organização de ferramentas e materiais",
        ],
    ),
    (
        "Cuidador domiciliar",
        &[
            "Acompanhamento em atividades diárias",
            "Organização da rotina",
            "Apoio no preparo de refeições",
            "Apoio a atividades de vida diária",
            "Alimentação, hidratação e mobilidade",
        ],
    ),
    (
        "Auxiliar de produção",
        &[
            "Montagem de produtos",
            "Embalagem e etiquetagem",
            "Conferência visual",
            "Abastecimento de linha de produção",
            "Inspeção visual e etiquetagem",
        ],
    ),
    (
        "Auxiliar de serviços gerais",
        &[
            "Organização de ambientes",
            "Movimentação de materiais",
            "Apoio em rotinas de manutenção",
            "Preparação de salas e eventos",
            "Reposição e controle de materiais",
        ],
    ),
    (
        "Recepcionista",
        &[
            "Recepção de visitantes",
            "Atendimento telefônico",
            "Organização de agendas",
            "Registro de recados e cadastros",
            "Agendamento e orientação ao público",
        ],
    ),
    (
        "Auxiliar de jardinagem",
        &[
            "Plantio de mudas",
            "Rega e cuidados com plantas",
            "Organização de ferramentas",
            "Preparo e manutenção de canteiros",
            "Rega e irrigação",
        ],
    ),
];

pub const SUGESTOES_GERAIS: &[(&str, &[&str])] = &[
    (
        "formacao",
        &[
            "Ensino fundamental incompleto",
            "Ensino fundamental cursando",
            "Ensino fundamental completo",
            "Ensino médio incompleto",
            "Ensino médio cursando",
            "Ensino médio completo",
            "Educação de Jovens e Adultos (EJA) cursando",
            "Educação de Jovens e Adultos (EJA) concluída",
            "Ensino técnico cursando",
            "Ensino técnico completo",
        ],
    ),
    (
        "cursos",
        &[
            "Informática básica",
            "Atendimento ao cliente",
            "Boas práticas na manipulação de alimentos",
            "Rotinas administrativas",
            "Introdução à logística",
            "Cuidados com pessoas idosas",
            "Introdução à jardinagem",
            "Organização e limpeza profissional",
        ],
    ),
    (
        "competencias",
        &[
            "Organização de materiais",
            "Trabalho em equipe",
            "Atendimento ao público",
        ],
    ),
    (
        "idiomas",
        &[
            "Inglês - Básico",
            "Inglês - Intermediário",
            "Inglês - Avançado",
            "Espanhol - Básico",
            "Espanhol - Intermediário",
            "Espanhol - Avançado",
            "Libras - Básico",
            "Libras - Intermediário",
            "Libras - Avançado",
        ],
    ),
];

pub const EXPERIENCIAS: &[(&str, &[&str])] = &[
    (
        "Auxiliar de cozinha",
        &[
            "Pré-preparo de legumes, verduras e outros ingredientes, com lavagem, corte e porcionamento conforme o cardápio e a sequência de montagem das refeições.",
            "Organização de cubas, utensílios e ingredientes na bancada antes do serviço, com os itens mais usados à mão e aviso à equipe quando faltava algum item.",
            "Apoio à distribuição das refeições, com conferência das porções e reposição das cubas para manter o atendimento no horário previsto.",
            "Higienização de utensílios, equipamentos de uso simples e bancadas ao longo do turno, com retirada de resíduos e preparação da área para o preparo seguinte.",
        ],
    ),
    (
        "Auxiliar de limpeza",
        &[
            "Higienização de pisos, superfícies e sanitários com os produtos e utensílios adequados a cada área, seguindo o roteiro de limpeza para liberar os espaços para uso.",
            "Sinalização de áreas com piso molhado, organização dos materiais no carrinho e guarda dos utensílios limpos e secos ao fim de cada etapa.",
            "Conferência e reposição de papel, sabonete e sacos de lixo nos ambientes atendidos, com aviso à equipe quando o material estava acabando.",
            "Separação e recolhimento dos resíduos nos pontos indicados, troca dos sacos e conferência das áreas de circulação antes de encerrar a rotina.",
        ],
    ),
    (
        "Atendimento e vendas",
        &[
            "Atendimento aos clientes no salão de vendas, com localização de produtos e esclarecimento de dúvidas sobre preço e disponibilidade para facilitar a escolha.",
            "Abastecimento de gôndolas com produtos do estoque e organização da exposição por categoria, respeitando o espaço da seção e a ordem de reposição da loja.",
            "Conferência de etiquetas de preço, validade e condições das embalagens durante a reposição, com separação de itens com problema e aviso de divergências à equipe.",
            "Separação e embalagem de pedidos para retirada, com conferência dos itens e das quantidades pela lista antes da entrega ao cliente.",
        ],
    ),
    (
        "Estoque e logística",
        &[
            "Apoio ao recebimento de mercadorias, com conferência de tipos, quantidades e condições das embalagens em relação ao pedido e sinalização de divergências antes da armazenagem.",
            "Organização do estoque por categoria e identificação dos lotes, com os itens e materiais mais usados em locais de fácil acesso para a equipe.",
            "Separação de pedidos pela lista de retirada, conferência final dos volumes e organização dos materiais na área de expedição por destino.",
            "Apoio ao inventário com contagem física por prateleira e registro das diferenças, para que a equipe verificasse entradas e saídas pendentes.",
        ],
    ),
    (
        "Ajudante de obras",
        &[
            "Separação de materiais e ferramentas e transporte até a frente de trabalho conforme a etapa da obra, mantendo livres os caminhos de circulação da equipe.",
            "Apoio ao preparo dos insumos e do local sob orientação do responsável, com recipientes e ferramentas organizados de acordo com a sequência de uso.",
            "Conferência das ferramentas na retirada e na devolução, limpeza dos itens de uso comum e aviso ao responsável sobre peças danificadas ou materiais em falta.",
            "Recolhimento de sobras e entulho para o ponto de descarte indicado, mantendo a área limpa e organizada para a continuidade da obra.",
        ],
    ),
    (
        "Cuidados e apoio domiciliar",
        &[
            "Acompanhamento de atividades de vida diária, com auxílio na higiene pessoal e na troca de roupas conforme a necessidade, respeitando as preferências, a privacidade e a autonomia da pessoa.",
            "Organização de refeições e água nos horários combinados e apoio à alimentação e à hidratação conforme a rotina orientada pela família.",
            "Companhia em caminhadas curtas e deslocamentos dentro de casa, com áreas de passagem livres e itens de uso diário sempre por perto.",
            "Registro de recados e de mudanças observadas na rotina, como alterações no apetite ou dificuldades de mobilidade, para informar o familiar responsável.",
        ],
    ),
    (
        "Indústria e produção",
        &[
            "Separação e contagem de componentes conforme a ordem de produção, com conferência de tipos e quantidades antes do abastecimento do posto de montagem.",
            "Montagem de kits na sequência orientada pela equipe, com conferência das peças e dos acessórios previstos antes de passar à embalagem.",
            "Inspeção visual de peças e embalagens, com separação de itens com avarias ou defeitos aparentes e aviso das ocorrências ao responsável da linha.",
            "Embalagem e etiquetagem de produtos acabados, com conferência da identificação e da quantidade prevista por caixa antes de encaminhar os volumes à próxima etapa.",
        ],
    ),
    (
        "Serviços gerais",
        &[
            "Preparação de salas de reunião e áreas de eventos, com distribuição de mesas, cadeiras e materiais conforme a atividade e conferência dos espaços antes da chegada do público.",
            "Limpeza e organização das áreas comuns e de apoio durante o uso, com recolhimento de resíduos e reposição de materiais de higiene e de consumo.",
            "Contagem dos itens usados após as atividades, separação dos materiais por tipo e guarda do que poderia ser reutilizado no próximo atendimento.",
            "Aviso ao responsável sobre materiais em falta e necessidades de conservação, com indicação do ambiente e do item para facilitar o encaminhamento.",
        ],
    ),
    (
        "Recepção e apoio administrativo",
        &[
            "Recepção de visitantes, com conferência da identificação e do motivo da visita, encaminhamento ao atendimento adequado e orientação sobre horários e acesso.",
            "Atendimento telefônico com anotação de contatos, horários e recados e encaminhamento das informações à equipe responsável para facilitar o retorno.",
            "Apoio ao agendamento de atendimentos e reuniões, com confirmação de horários com as pessoas envolvidas e aviso de remarcações conforme a agenda do setor.",
            "Organização de fichas e cadastros por ordem de atendimento, com conferência dos campos preenchidos e encaminhamento dos documentos à equipe responsável pela atualização.",
        ],
    ),
    (
        "Jardinagem e áreas verdes",
        &[
            "Preparo de canteiros com retirada de ervas daninhas e revolvimento da terra para o plantio, usando enxada e rastelo de acordo com a área e o tipo de muda.",
            "Rega e acompanhamento da condição das plantas, com ajuste da irrigação conforme a umidade observada no canteiro e a rotina de manutenção do local.",
            "Apoio à poda simples e ao replantio de mudas sob orientação, com separação de folhagens e resíduos verdes para manter livres os canteiros e as passagens.",
            "Limpeza e guarda de ferramentas manuais, como tesouras, pás e rastelos, com aviso ao responsável quando algum item precisava de manutenção.",
        ],
    ),
    (
        "Coleta e triagem de recicláveis",
        &[
            "Apoio à coleta seletiva em pontos de entrega, com conferência dos recipientes na chegada e separação dos resíduos misturados antes da distribuição na área de triagem.",
            "Classificação de papel, papelão, vidro, metal e plástico por tipo e condição do material, com separação de rejeitos e identificação dos lotes recuperados.",
            "Apoio à pesagem e ao registro dos materiais por categoria e acondicionamento dos lotes em sacos ou caixas identificados para facilitar a conferência na retirada.",
            "Organização dos lotes nas áreas de armazenamento e preparação do encaminhamento à cooperativa ou ao ponto de retirada, com as áreas de circulação desobstruídas.",
        ],
    ),
];

/// Título sugerido para a atividade de cada setor de [`EXPERIENCIAS`], na mesma ordem.
/// O nome do setor descreve a área; o título é o que aparece como experiência no PDF.
pub const TITULOS_SETORES: &[&str] = &[
    "Auxiliar de cozinha",
    "Auxiliar de limpeza",
    "Atendente de loja",
    "Auxiliar de estoque",
    "Ajudante de obras",
    "Cuidador domiciliar",
    "Auxiliar de produção",
    "Auxiliar de serviços gerais",
    "Recepcionista",
    "Auxiliar de jardinagem",
    "Coleta e triagem de recicláveis",
];

pub const CONTEXTOS: &[&str] = &[
    "Trabalho por conta própria",
    "Trabalho eventual (bico)",
    "Cooperativa ou associação",
    "Atividade comunitária",
    "Voluntariado",
    "Apoio familiar",
    "Emprego formal",
];

pub const MESES: &[&str] = &[
    "Janeiro",
    "Fevereiro",
    "Março",
    "Abril",
    "Maio",
    "Junho",
    "Julho",
    "Agosto",
    "Setembro",
    "Outubro",
    "Novembro",
    "Dezembro",
];

pub const ACOES: &[(&str, &[&str])] = &[
    (
        "Separação de",
        &["separava", "separei", "separo", "separar"],
    ),
    (
        "Coleta de",
        &[
            "coletava", "coletei", "coleto", "coletar", "recolhia", "recolhi", "recolho",
            "recolher",
        ],
    ),
    (
        "Organização de",
        &["organizava", "organizei", "organizo", "organizar"],
    ),
    ("Limpeza de", &["limpava", "limpei", "limpo", "limpar"]),
    (
        "Preparo de",
        &["preparava", "preparei", "preparo", "preparar"],
    ),
    (
        "Conferência de",
        &["conferia", "conferi", "confiro", "conferir"],
    ),
    (
        "Entrega de",
        &["entregava", "entreguei", "entrego", "entregar"],
    ),
    ("Montagem de", &["montava", "montei", "monto", "montar"]),
    (
        "Distribuição de",
        &["distribuía", "distribuí", "distribuo", "distribuir"],
    ),
    ("Reposição de", &["repunha", "repus", "reponho", "repor"]),
    ("Cuidado de", &["cuidava", "cuidei", "cuido", "cuidar"]),
    ("Atendimento a", &["atendia", "atendi", "atendo", "atender"]),
];
