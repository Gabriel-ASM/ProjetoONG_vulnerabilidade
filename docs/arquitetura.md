# Avaliação e decisões de arquitetura

## Aplicativo nativo em Rust

O executável usa Win32 para as telas e caixas de diálogo, e gera e lê arquivos locais com bibliotecas compiladas no binário. A planilha continua na aba `Pessoas`, com as mesmas 13 colunas, UUIDs e filtros. Diretórios de dados, cópias de segurança e importação somente para leitura continuam acessíveis pela interface.

A exportação e a prévia usam a mesma composição paginada. A prévia chama a API `Windows.Data.Pdf` diretamente em uma thread de trabalho, mantém até três páginas rasterizadas em memória e descarta o conteúdo ao trocar de atendimento. A interface ajusta os controles à escala do Windows e permite alternar entre dados e prévia quando a janela é estreita.

| Módulo | Responsabilidade |
| --- | --- |
| [Cadastro e experiências](../rust/src/dominio.rs) | Validação de campos, perfil profissional, interpretação do histórico, entrevista e presets |
| [Planilha e recuperação](../rust/src/banco.rs) | Leitura de XLSX, gravação por substituição, backup, controle de conflitos e migração SQLite |
| [Currículo por vaga](../rust/src/vagas.rs) | Normalização de termos, recomendação e composição de uma versão temporária |
| [PDF A4](../rust/src/curriculo.rs) | Fotos, composição, paginação e exportação |
| [Prévia do Windows](../rust/src/previa.rs) | Rasterização em memória pelo sistema |
| [Interface](../rust/src/ui/mod.rs) | Cadastro assistido, revisão, busca e ferramentas de dados |

### Comparação com a distribuição Python

Foram comparados os dois ZIPs de distribuição extraídos em pastas separadas no mesmo Windows 11 x64. O tempo vai do início do processo até a janela ficar visível. A memória mede o conjunto residente do processo nesse momento. Os números são medianas de oito aberturas por versão, alternando as versões após uma abertura de aquecimento.

| Métrica | Python | Rust |
| --- | ---: | ---: |
| Tamanho do ZIP | 16,26 MB | 3,30 MB |
| Arquivos extraídos | 31,57 MB | 7,55 MB |
| Tempo até a janela aparecer | 236,8 ms | 39,9 ms |
| Memória residente na abertura | 34,66 MB | 11,45 MB |

A referência em Python está descrita abaixo. Seus módulos e procedimentos de build servem para verificar paridade com a distribuição anterior.

## Diagnóstico do código recebido

| Achado | Efeito no atendimento | Mudança |
| --- | --- | --- |
| CPF, nascimento, endereço e todos os contatos obrigatórios | Impede cadastrar pessoas sem documentos ou contatos | Somente nome obrigatório; contato de referência opcional |
| Cadastro e edição duplicados, formulário longo | Manutenção difícil e maior carga de preenchimento | Um fluxo em seis etapas para criar e editar |
| Geração de PDF não conectada à interface | Operador depende de script separado | Revisão e botão para gerar PDF |
| Tuplas posicionais entre módulos | Alterações de campos são frágeis | Modelo `Candidato` com nomes explícitos |
| SQLite e saída relativos à pasta atual | Atalhos e instalações podem ler outra base ou falhar por permissão | Dados na pasta do usuário; PDF em destino escolhido |
| WeasyPrint e Jinja para um documento simples | Dependências adicionais para distribuir no Windows | ReportLab, sem motor HTML/CSS |
| Ausência de testes e instruções de build | Distribuição sem verificação repetível | Testes de persistência, migração, PDF, interface e build |
| Base de pessoas e caches no Git | Dados privados entram no versionamento | Remoção do índice e regras de exclusão; histórico anterior ainda requer tratamento |

## Arquitetura adotada

```text
main.py → interface.py (Tkinter/ttk)
              ├── dominio.py (Candidato e validação)
              ├── banco.py (repositório Excel e importação SQLite)
              ├── experiencias.py (entrevista, formatação e leitura das experiências)
              ├── curriculo.py (composição do PDF com ReportLab)
              ├── interface_previa.py (prévia A4, páginas e zoom)
              │     ├── curriculo.py (PDF em memória)
              │     └── previa_windows.py (renderização pela API do Windows)
              └── interface_vaga.py (seleção de conteúdo na revisão)
                    └── vagas.py (comparação local e composição da versão)
```

O cadastro e o PDF usam o mesmo modelo `Candidato`. A planilha guarda o cadastro geral, e a revisão usa esse cadastro ou uma versão por vaga para compor o documento. [Modelo de dados](../python/dominio.py) · [Revisão e exportação](../python/interface.py)

## Funcionalidades e decisões de implementação

### Prévia A4 na revisão

A prévia exibe o PDF paginado com zoom e navegação. Ela se atualiza quando o atendente retorna de uma edição ou troca o modelo, a foto ou a versão da vaga. Em janelas largas, aparece ao lado dos dados do currículo. Em janelas estreitas, os botões **Dados do currículo** e **Prévia A4** alternam a área visível.

A prévia e a exportação usam a mesma composição do ReportLab, incluindo margens, estilos e quebras de página. Uma tarefa em segundo plano gera o PDF em memória e usa a API `Windows.Data.Pdf` via Windows PowerShell 5.1 para renderizar a página em PNG. Usar o renderizador do sistema mantém pequeno o pacote do aplicativo. Os bytes passam pela entrada e saída padrão do processo, e a prévia mantém o PDF e até três páginas renderizadas em memória. Se o renderizador estiver indisponível, a exportação continua acessível. [Prévia](../python/interface_previa.py) · [Renderização no Windows](../python/previa_windows.py) · [Composição do PDF](../python/curriculo.py)

### Entrevista guiada de experiências

Na etapa de experiências, a entrevista pergunta pela atividade, pela tarefa e, opcionalmente, pelos materiais e pela finalidade. Regras locais reformulam verbos frequentes e combinam os elementos informados. Por exemplo, “Eu separava papelão e plástico” pode virar “Separação de papelão e plástico para encaminhamento à reciclagem” quando a finalidade também é informada. É possível montar várias frases, editá-las com a pessoa atendida e confirmar o texto antes de incluí-lo.

A entrevista grava as tarefas no mesmo formato usado pelo preenchimento livre e pelos presets. Isso permite usar os três caminhos no mesmo cadastro e ler trajetórias registradas em versões anteriores. [Regras e formatação de experiências](../python/experiencias.py)

### Currículos por vaga a partir do mesmo cadastro

Na revisão, **Adaptar para vaga** pede o cargo ou a área e aceita a descrição da vaga. A comparação local procura palavras em comum entre o anúncio e as experiências e habilidades registradas. Ela normaliza maiúsculas, acentos e alguns plurais, mostra os termos encontrados e ordena os itens pelo número de coincidências. O atendente confirma a seleção e pode incluir manualmente qualquer experiência ou habilidade já registrada.

A versão usa o cargo informado como objetivo e reúne apenas os itens selecionados, preservando dados de contato, escolaridade, cursos e idiomas. É possível alternar entre o currículo geral e várias versões durante o atendimento. As escolhas ficam em memória e a planilha guarda o cadastro geral. O anúncio serve somente à comparação local, e cada versão exportada gera um PDF com nome sugerido pelo cargo. [Seleção na interface](../python/interface_vaga.py) · [Comparação e aplicação da versão](../python/vagas.py)

## Excel versus SQLite

A mudança para Excel atende à preferência de operação e portabilidade dos dados, **não** a uma vantagem de desempenho. Cada consulta lê a planilha; cada alteração regrava o arquivo. SQLite seria minha escolha técnica para bases maiores, mais alterações ou maior exigência transacional, com exportação Excel para a equipe. A interface e o modelo ficam separados para permitir essa troca futura.

Identificadores UUID preservam homônimos. O bloqueio do sistema operacional serializa gravações do aplicativo, e a substituição do arquivo a partir de um temporário na mesma pasta evita escrita parcial na base. Após a gravação, a versão anterior é publicada como backup. Se a publicação falhar, a cópia preparada continua disponível. O aplicativo compara a versão que o atendente abriu com a versão salva antes de editar ou excluir e preserva o formulário em caso de conflito. Valores digitados são gravados como texto. Cabeçalhos inválidos, IDs repetidos e fórmulas introduzidas externamente interrompem a leitura.

O aplicativo é destinado a um atendente por vez. O bloqueio coordena apenas as instâncias do aplicativo. A área de dados permite restaurar manualmente uma cópia validada e guarda a planilha substituída. Faça cópias externas em local protegido para recuperação em caso de falha do disco. A planilha operacional é reconstruída a cada edição. A documentação do openpyxl descreve os limites de preservação de recursos do Excel. [Documentação do openpyxl](https://openpyxl.readthedocs.io/en/stable/tutorial.html)

## Linguagem, distribuição e desempenho

| Alternativa | Avaliação para este projeto |
| --- | --- |
| Python + Tkinter/ttk | Reaproveita a base, interface nativa simples, sem navegador. Adotado; inclui runtime na distribuição. |
| C# + WinForms | Alternativa coerente se o produto se tornar exclusivamente Windows e houver equipe com experiência .NET. Exigiria reescrita e nova validação. |
| Electron | Não escolhido: adiciona um navegador ao aplicativo, sem necessidade para este fluxo. |
| Rust/Go com interface desktop | Considerar apenas após medir gargalos e avaliar manutenção pela equipe; trocar linguagem isoladamente não resolve o fluxo. |

Não há evidência de que a linguagem fosse o gargalo original. A recomendação é medir inicialização, memória e operações na máquina real da ONG antes de investir em reescrita. Não se promete desempenho em hardware que não foi testado.

O pacote usa `--onedir`, pois `--onefile` extrai dependências ao iniciar e tende a demorar mais, conforme a [documentação oficial do PyInstaller](https://pyinstaller.org/en/stable/operating-mode.html). A entrega é um ZIP com pasta e executável; um instalador com atalho pode ser a próxima melhoria após piloto. Nenhum cadastro, currículo privado ou base antiga é incluído no pacote.

Para reduzir o tamanho, o build exclui bibliotecas científicas opcionais, componentes de imagem fora do fluxo de fotos JPG/PNG, incluindo AVIF, WebP e conversão de perfil de cor, e módulos TLS/OpenSSL fora do fluxo offline. O ZIP usa Deflate no nível 9. Para reduzir o custo de inicialização, `openpyxl` é importado ao acessar a planilha e `sqlite3` somente durante a importação de uma base legada. [Script de build](../python/build.ps1) · [Acesso aos dados](../python/banco.py)

| Métrica | Build de referência | Build atual | Redução |
| --- | ---: | ---: | ---: |
| Tamanho do ZIP | 23,69 MB | 16,26 MB | 31% |
| Pasta extraída | 46,45 MB | 31,57 MB | 32% |
| Tempo até a janela aparecer | 411 ms | 253 ms | 38% |
| Memória residente na abertura | 47,7 MB | 37,1 MB | 22% |

A referência foi compilada antes dessas mudanças. Os dois builds usaram um ambiente isolado com Python 3.14.2 e PyInstaller 6.22.3. Os valores de tempo e memória são medianas de oito aberturas alternadas por versão, após uma rodada de aquecimento, no mesmo Windows 11 x64. A memória residente foi medida logo após a janela aparecer. O ZIP atual foi extraído em uma pasta separada para a verificação.

## Modelo do currículo e próximos critérios de aceite

Referência preservada: nome centralizado, linha de contatos, uma coluna, seções com divisórias e experiências descritas por tarefas. Adaptações: português, fonte de corpo maior, escolaridade incompleta, períodos aproximados, experiências informais e ausência de campos estigmatizantes. Seções vazias desaparecem. Conteúdo longo continua em outras páginas sem reduzir tudo a fonte minúscula. O assistente de experiências monta texto editável; ainda não há coleção estruturada de empregos com ordenação automática.

Antes de uso amplo: realizar um atendimento acompanhado em uma ONG, testar teclado, escala de tela e impressão na máquina mais modesta disponível, observar dúvidas nas seis etapas e validar o contato de referência com a organização. A execução local e os testes automatizados não substituem esse piloto.

## Inclusão produtiva na etapa de experiências

A Lei nº 14.821, de 16 de janeiro de 2024, institui a Política Nacional de Trabalho Digno e Cidadania para a População em Situação de Rua. Usamos como referências para o atendimento a dignidade, o atendimento humanizado e a igualdade de oportunidades (art. 2º), a diversidade de trajetórias de trabalho e o incentivo ao cooperativismo (art. 3º) e a valorização dos saberes adquiridos na vida e no trabalho (art. 11, § 1º, II). [Texto oficial da Lei nº 14.821/2024](https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2024/lei/l14821.htm)

| Referência | Aplicação no projeto |
| --- | --- |
| Art. 2º, I, VI e XI | A interface orienta o atendente a conversar com a pessoa e usar apenas tarefas confirmadas. Contexto, local e datas podem ficar em branco. |
| Art. 3º, II e VII | O assistente aceita contextos como trabalho por conta própria, bico, cooperativa, atividade comunitária, voluntariado, apoio familiar ou emprego formal. O contexto escolhido é editável no texto da experiência. |
| Art. 11, § 1º, II | O roteiro pergunta pelas tarefas, pelos materiais usados e pelo que a pessoa aprendeu. **Coleta e triagem de recicláveis** é o 11º preset e oferece tarefas editáveis de separação, organização e encaminhamento de materiais. |

**Durante o atendimento**, pergunte “O que você fazia?”, “Que materiais ou ferramentas usava?” e “O que aprendeu com essa atividade?”. Ajude a pessoa a escolher o que incluir. Na revisão, confira se as tarefas correspondem ao relato e se local ou contexto podem expor informações pessoais que ela prefere preservar. O aplicativo apoia a preparação do currículo. Para orientação profissional e encaminhamento, a lei prevê uma rede de CatRua e articulação com o Sine (arts. 6º e 7º). [Texto oficial da Lei nº 14.821/2024](https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2024/lei/l14821.htm)

## Verificação desta entrega

- Os 20 testes automatizados cobrem cadastro, homônimos, células de texto, validação, gravação e backup sob falha, conflitos de edição, restauração, importação íntegra e PDF A4 multipágina. [Suíte de testes](../python/tests/test_app.py)
- O roteiro em Tk percorre as seis etapas com dados fictícios. Verifica a edição de uma frase da entrevista, dois PDFs por vaga gerados do mesmo cadastro, zoom e navegação na prévia, tabulação, rolagem e layout a 125% e 150%. Também exercita cancelamento, nova tentativa de exportação, busca ao reabrir a janela e restauração. [Roteiro de interface](../python/scripts/verificar_interface.py)
- O modo `--smoke-test` passou no executável extraído do ZIP. Ele abre Tk, salva, edita e restaura uma planilha, importa uma base SQLite de teste e verifica JPG com orientação EXIF, PNG e geração e renderização dos três modelos multipágina. [Teste do pacote](../python/main.py)
- O aceite do piloto depende de atendimento acompanhado e impressão no equipamento da ONG. O tamanho do pacote depende do ambiente de build.
