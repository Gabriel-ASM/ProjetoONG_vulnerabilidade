# Currículo Solidário

Aplicativo Windows offline para ONGs que ajudam pessoas a montar um currículo. O atendimento tem seis etapas, permite retomar cadastros e gera um PDF A4. Somente o nome é obrigatório. O arquivo de cadastros pode ser aberto no Excel.

## Baixar e usar

- [Aplicativo atualizado para Windows x64](https://github.com/Gabriel-ASM/ProjetoONG_vulnerabilidade/releases/latest/download/CurriculoSolidario-Windows-x64.zip)
- [13 currículos fictícios de exemplo](https://github.com/Gabriel-ASM/ProjetoONG_vulnerabilidade/releases/latest/download/exemplos-curriculos.zip)
- [Versão anterior em Python](https://github.com/Gabriel-ASM/ProjetoONG_vulnerabilidade/releases/latest/download/CurriculoSolidario-Windows.zip)

Extraia o ZIP do aplicativo atualizado e abra `CurriculoSolidario.exe`. Ele funciona offline e dispensa a instalação de Python, Excel e PowerShell. A versão anterior em Python precisa ser mantida junto à pasta `_internal` do seu próprio ZIP.

1. Escolha **Novo currículo**. Preencha contato, objetivo, escolaridade e cursos, experiências, habilidades e idiomas junto com a pessoa.
2. Use **Salvar cadastro** a qualquer momento. Para retomar, volte à tela inicial e escolha **Buscar cadastro**.
3. Na **Revisão**, confira o perfil profissional, gerado com base nas informações do cadastro. Use **Editar** para corrigir os campos de origem.
4. Escolha **Clássico**, **Estilizado** ou **Com foto**. A **Prévia A4** permite trocar de página e ajustar o zoom. O modelo com foto aceita JPG e PNG.
5. Clique em **Salvar e gerar PDF** e escolha um destino. Use **Abrir PDF** para conferir ou imprimir, ou **Abrir pasta** para encontrar o arquivo.

## Preencher experiências e adaptar para uma vaga

- **Entrevista guiada** ajuda a descrever uma tarefa por vez. Informe a ação, os materiais usados e a finalidade, depois selecione **Montar frase**. Em **Continuar**, revise as frases e acrescente os dados opcionais.
- **Partir de um setor** oferece 11 setores com tarefas editáveis. Elas começam desmarcadas. Selecione só as tarefas confirmadas e use **Outras tarefas ou ajustes** para descrever o que foi diferente.
- **Preencher em branco** serve para qualquer experiência, incluindo bicos, voluntariado, trabalhos por conta própria e cuidados familiares. Se a pessoa lembrar apenas um período aproximado, use **Ou descreva o período**.
- Na lista, use **Editar**, **Remover**, **Subir** e **Descer**. **Editar como texto** abre o conteúdo completo para ajustes livres.

Para adaptar o PDF, na revisão escolha **Adaptar para vaga**. Informe o cargo e, se tiver, cole o anúncio. O aplicativo destaca palavras em comum para ajudar a selecionar experiências e habilidades já registradas. Alterne entre **Currículo geral** e as versões durante o atendimento. Cada exportação gera um PDF separado.

Use o nome pelo qual a pessoa deseja ser chamada, inclusive o nome social. Telefone, e-mail e referência autorizada são opcionais. O aplicativo verifica o formato de contatos novos ou alterados. Informe apenas atividades e qualificações confirmadas pela pessoa e revise o PDF antes de compartilhar. [Pesquisa dos presets e anúncios consultados](docs/revisao-presets.md)

## Cadastros, cópias e migração

A planilha fica em `%LOCALAPPDATA%\CurriculoSolidario\candidatos.xlsx`, na pasta do usuário do Windows. Cada conta tem sua própria base. A foto é incorporada ao PDF e fica fora da planilha. O anúncio de vaga é usado durante o atendimento.

- Feche a planilha no Excel antes de salvar pelo aplicativo. Mantenha os cabeçalhos e a coluna `id`.
- Em **Dados e cópias de segurança**, use **Salvar cópia de segurança** para guardar uma cópia em um local protegido. **Restaurar cópia** valida o arquivo e preserva separadamente a planilha que foi substituída.
- Para migrar uma base SQLite, abra **Importar cadastros da versão antiga** e selecione o arquivo `.db` antes de cadastrar novas pessoas. O aplicativo valida os registros antes de gravar no destino. CPF, nascimento e endereço completo ficam no arquivo de origem.
- Planilhas, backups e PDFs são arquivos locais sem criptografia do aplicativo. Restrinja o acesso a esses arquivos. Excluir um cadastro do aplicativo mantém os PDFs já exportados e as cópias antigas.

## Desenvolver, testar e empacotar

Execute os comandos na raiz do projeto, em Windows x64. Use o Rust com alvo MSVC e as ferramentas C++ do Visual Studio com Windows SDK. A versão mínima de Rust está em `rust/Cargo.toml`.

```powershell
cargo run --locked
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked -- --smoke-test
cargo run --locked --release -- --gerar-exemplos
cargo run --locked --release -- --empacotar
```

O empacotamento gera `dist/CurriculoSolidario-Windows-x64.zip`, com o executável autônomo, o guia de uso e as licenças. O gerador usa o mesmo exportador da interface e grava as amostras fictícias em `output/pdf/`.

Para validar a interface do executável com dados fictícios, use o verificador Windows. Ele usa Python para automatizar os testes e conferir os resultados.

```powershell
python -m pip install -r python/requirements-dev.txt
python rust/scripts/verificar_interface.py target/release/CurriculoSolidario.exe
```

A versão legada fica em `python/`. Depois de instalar as dependências, execute `python python/main.py` a partir da raiz. Para testar ou empacotar a versão legada:

```powershell
Push-Location python
try {
    python -m unittest discover -s tests -v
} finally {
    Pop-Location
}
powershell -NoProfile -ExecutionPolicy Bypass -File python/build.ps1
```

Em desenvolvimento, defina `ONG_DADOS` para usar uma pasta de dados separada da base de atendimento.

## Projeto e apresentações

- [Arquitetura e decisões de implementação](docs/arquitetura.md)
- [Apresentação em PDF](docs/apresentacao/apresentacao.pdf) e [arquivo editável em PowerPoint](docs/apresentacao/apresentacao.pptx)
- [Slides revisados em PDF](docs/apresentacao/slides-v2.pdf)

Mantenha arquivos pessoais em `privado/` e use dados fictícios em exemplos compartilhados. O histórico anterior contém uma base de cadastros e exige revisão antes de qualquer mudança de visibilidade do repositório.
