import os
import sqlite3
import tempfile
import unittest
from dataclasses import asdict
from pathlib import Path
from io import BytesIO
from unittest.mock import patch
from openpyxl import Workbook, load_workbook
from PIL import Image
from pypdf import PdfReader
from banco import Repositorio
from curriculo import gerar_curriculo, preparar_foto
from dominio import Candidato, MODELOS_PDF
from experiencias import PRESETS, formatar_experiencia, formatar_periodo, ler_experiencias, normalizar_periodo
from presets import CARGOS, habilidades_do_cargo


class TestAplicacao(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.raiz = Path(self.temp.name)
        self.repo = Repositorio(self.raiz / "pessoas.xlsx")

    def test_crud_identidade_backup_e_formulas(self):
        p = Candidato(nome="Pessoa Exemplo", telefone="001234", competencias="=1+1")
        self.repo.salvar(p)
        outro = Candidato(nome=p.nome)
        self.repo.salvar(outro)
        self.assertNotEqual(p.id, outro.id)
        self.assertTrue(self.repo.caminho.with_suffix(".backup.xlsx").exists())
        lido = next(x for x in self.repo.listar() if x.id == p.id)
        self.assertEqual(lido.telefone, "001234")
        self.assertEqual(lido.competencias, "=1+1")
        p.nome = "Nome social"
        self.repo.salvar(p)
        self.assertEqual(len(self.repo.listar("SOCIAL")), 1)
        self.repo.excluir(p.id)
        self.assertEqual([x.id for x in self.repo.listar()], [outro.id])

    def test_falha_gravacao_preserva_original(self):
        p = Candidato(nome="Original")
        self.repo.salvar(p)
        p.nome = "Segunda versão"
        self.repo.salvar(p)
        anterior = self.repo.caminho.read_bytes()
        backup_anterior = self.repo.caminho_backup.read_bytes()
        p.nome = "Alterado"
        with patch("banco.os.replace", side_effect=PermissionError):
            with self.assertRaises(ValueError):
                self.repo.salvar(p)
        self.assertEqual(self.repo.caminho.read_bytes(), anterior)
        self.assertEqual(self.repo.caminho_backup.read_bytes(), backup_anterior)

    def test_falha_isolada_no_backup_preserva_copia_e_grava_cadastro(self):
        pessoa = Candidato(nome="Primeira versão")
        self.repo.salvar(pessoa)
        pessoa.nome = "Segunda versão"
        self.repo.salvar(pessoa)
        segunda_versao = self.repo.caminho.read_bytes()
        backup_anterior = self.repo.caminho_backup.read_bytes()
        substituir = os.replace

        def registrar(origem, destino):
            if destino == self.repo.caminho_backup:
                raise PermissionError
            substituir(origem, destino)

        pessoa.nome = "Terceira versão"
        with patch("banco.os.replace", side_effect=registrar):
            self.assertEqual(self.repo.salvar(pessoa), pessoa.id)
        self.assertEqual(self.repo.listar()[0].nome, "Terceira versão")
        self.assertEqual(self.repo.caminho_backup.read_bytes(), backup_anterior)
        self.assertEqual(self.repo.aviso_backup.read_bytes(), segunda_versao)

    def test_edicao_desatualizada_e_exclusao_de_cadastro_aberto(self):
        pessoa = Candidato(nome="Primeira versão")
        self.repo.salvar(pessoa)
        original = asdict(pessoa)
        desatualizado = self.repo.listar()[0]
        pessoa.nome = "Alteração salva"
        self.repo.salvar(pessoa, original=original)
        desatualizado.nome = "Alteração pendente"
        with self.assertRaisesRegex(ValueError, "outra janela"):
            self.repo.salvar(desatualizado, original=original)
        with self.assertRaisesRegex(ValueError, "outra janela"):
            self.repo.excluir(pessoa.id, original=original)
        self.assertEqual(self.repo.listar()[0].nome, "Alteração salva")
        self.repo.excluir(pessoa.id, original=asdict(pessoa))
        with self.assertRaisesRegex(ValueError, "excluído"):
            self.repo.salvar(desatualizado, original=original)

    def test_restauracao_valida_preserva_base_e_rejeita_planilha_danificada(self):
        pessoa = Candidato(nome="Pessoa fictícia")
        self.repo.salvar(pessoa)
        copia = self.raiz / "copia.xlsx"
        self.repo.copiar(copia)
        pessoa.nome = "Versão atual"
        self.repo.salvar(pessoa)
        anterior = self.repo.caminho.read_bytes()
        invalida = self.raiz / "invalida.xlsx"
        invalida.write_bytes(b"arquivo danificado")
        with self.assertRaisesRegex(ValueError, "Planilha inválida"):
            self.repo.restaurar(invalida)
        self.assertEqual(self.repo.caminho.read_bytes(), anterior)
        preservada = self.repo.restaurar(copia)
        self.assertEqual(preservada.read_bytes(), anterior)
        self.assertEqual(self.repo.listar()[0].nome, "Pessoa fictícia")
        self.assertEqual(self.repo.caminho.read_bytes(), copia.read_bytes())

    def test_base_vazia_ou_danificada_indica_restauracao(self):
        wb = Workbook()
        wb.active.title = "Pessoas"
        wb.save(self.repo.caminho)
        wb.close()
        with self.assertRaisesRegex(ValueError, "restaurar"):
            self.repo.listar()
        self.repo.caminho.write_bytes(b"arquivo danificado")
        with self.assertRaisesRegex(ValueError, "restaurar"):
            self.repo.listar()

    def test_nome_obrigatorio_e_contatos_opcionais(self):
        with self.assertRaises(ValueError):
            self.repo.salvar(Candidato())
        self.repo.salvar(Candidato(nome="Pessoa"))
        with self.assertRaises(ValueError):
            self.repo.salvar(Candidato(nome="Pessoa", email="invalido"))

    def test_planilha_adulterada_nao_sobrescrita(self):
        self.repo.salvar(Candidato(nome="Pessoa"))
        wb = load_workbook(self.repo.caminho)
        wb.active["A1"] = "Outra coluna"
        wb.save(self.repo.caminho)
        wb.close()
        anterior = self.repo.caminho.read_bytes()
        with self.assertRaises(ValueError):
            self.repo.salvar(Candidato(nome="Nova pessoa"))
        self.assertEqual(anterior, self.repo.caminho.read_bytes())

    def test_importacao_preserva_origem_e_nao_duplica(self):
        origem = self.raiz / "antigo.db"
        with sqlite3.connect(origem) as conn:
            conn.execute("CREATE TABLE candidatos (nome_completo TEXT, cpf TEXT, endereco TEXT)")
            conn.execute("INSERT INTO candidatos VALUES ('Exemplo', 'DOCUMENTO PRIVADO', 'ENDEREÇO PRIVADO')")
        conn.close()
        anterior = origem.read_bytes()
        self.assertEqual(self.repo.importar_sqlite(origem), 1)
        self.assertEqual(origem.read_bytes(), anterior)
        self.assertEqual(self.repo.listar()[0].cidade, "")
        with self.assertRaises(ValueError):
            self.repo.importar_sqlite(origem)

    def test_importacao_invalida_nao_grava_parcialmente(self):
        origem = self.raiz / "antigo.db"
        with sqlite3.connect(origem) as conn:
            conn.execute("CREATE TABLE candidatos (nome_completo TEXT, email TEXT)")
            conn.executemany("INSERT INTO candidatos VALUES (?, ?)", [
                ("Pessoa fictícia", ""), ("Outra pessoa fictícia", "inválido"), ("", ""),
            ])
        conn.close()
        anterior = origem.read_bytes()
        with self.assertRaisesRegex(ValueError, "2 cadastro"):
            self.repo.importar_sqlite(origem)
        self.assertFalse(self.repo.caminho.exists())
        self.assertEqual(origem.read_bytes(), anterior)

    def test_pdf_escapa_markup_e_omite_secoes_vazias(self):
        p = Candidato(nome="Pessoa <Exemplo> & Teste", experiencias="Trabalho informal\nOrganização e limpeza")
        destino = self.raiz / "curriculo.pdf"
        gerar_curriculo(p, destino)
        texto = "".join(page.extract_text() for page in PdfReader(destino).pages)
        self.assertIn("Pessoa <Exemplo> & Teste", texto)
        self.assertIn("Trabalho informal", texto)
        self.assertNotIn("IDIOMAS", texto)
        self.assertNotIn("CPF", texto)

    def test_pdf_longo_nao_perde_conteudo(self):
        destino = self.raiz / "longo.pdf"
        gerar_curriculo(Candidato(nome="Pessoa", experiencias="Atividade realizada com atenção.\n" * 180 + "FIM DA TRAJETÓRIA"), destino)
        pdf = PdfReader(destino)
        self.assertGreater(len(pdf.pages), 1)
        for pagina in pdf.pages:
            self.assertAlmostEqual(float(pagina.mediabox.width), 210 * 72 / 25.4, places=3)
            self.assertAlmostEqual(float(pagina.mediabox.height), 297 * 72 / 25.4, places=3)
        self.assertIn("FIM DA TRAJETÓRIA", pdf.pages[-1].extract_text())

    def test_modelos_multipagina_e_foto_somente_no_modelo_escolhido(self):
        origem = self.raiz / "foto.png"
        Image.new("RGBA", (160, 90), (64, 89, 95, 160)).save(origem)
        foto = preparar_foto(origem)
        with Image.open(BytesIO(foto)) as retrato:
            self.assertEqual(retrato.size, (450, 600))
            self.assertFalse(retrato.getexif())
        pessoa = Candidato(nome="Pessoa Exemplo", experiencias="Atividade fictícia.\n" * 150 + "Fim do histórico")
        for modelo in MODELOS_PDF:
            with self.subTest(modelo=modelo):
                pdf = PdfReader(gerar_curriculo(pessoa, self.raiz / f"{modelo}.pdf", modelo, foto))
                self.assertGreater(len(pdf.pages), 1)
                self.assertIn("Fim do histórico", pdf.pages[-1].extract_text())
                self.assertEqual(len(pdf.pages[0].images), int(modelo == "Com foto"))

        with self.assertRaisesRegex(ValueError, "Selecione uma foto"):
            gerar_curriculo(pessoa, self.raiz / "sem-foto.pdf", "Com foto")
        origem.write_bytes(b"imagem invalida")
        with self.assertRaisesRegex(ValueError, "JPG ou PNG"):
            preparar_foto(origem)

    def test_periodos_com_datas_parciais_e_atividade_atual(self):
        self.assertEqual(formatar_periodo("", "", "", ""), "")
        self.assertEqual(formatar_periodo("2021", "", "2023", ""), "2021 - 2023")
        self.assertEqual(formatar_periodo("2021", "Março", "", "", True), "mar/2021 - atual")
        self.assertEqual(formatar_periodo("", "", "2024", "Junho"), "até jun/2024")
        with self.assertRaisesRegex(ValueError, "posterior"):
            formatar_periodo("2024", "Março", "2024", "Janeiro")
        with self.assertRaisesRegex(ValueError, "ano"):
            formatar_periodo("", "Janeiro", "", "")

    def test_periodos_antigos_e_personalizados(self):
        self.assertEqual(normalizar_periodo("Julho/2022 a 2025"), "jul/2022 - 2025")
        self.assertEqual(normalizar_periodo("07/2022 – Atual"), "jul/2022 - atual")
        self.assertEqual(normalizar_periodo("Início em 2021"), "início em 2021")
        self.assertEqual(normalizar_periodo("Fins de semana em 2024"), "Fins de semana em 2024")
        with self.assertRaisesRegex(ValueError, "posterior"):
            normalizar_periodo("out/2025 - jul/2025")
        experiencia, = ler_experiencias(formatar_experiencia("Doações", "Projeto 2024", "Durante as férias", "Conferência."))
        self.assertEqual((experiencia.organizacao, experiencia.periodo), ("Projeto 2024", "Durante as férias"))

    def test_pdf_destaca_atividade_e_organizacao_e_formata_periodo_legado(self):
        pessoa = Candidato(nome="Pessoa Exemplo", experiencias=(
            "Triagem de recicláveis | Cooperativa ou associação | Cooperativa Exemplo | jul/2022 a 2025\n"
            "- Separei papel e plástico antes da retirada.\n\n"
            "Organização de doações | Voluntariado | Início em 2021\n"
            "- Conferi os itens recebidos."
        ))
        pdf = PdfReader(gerar_curriculo(pessoa, self.raiz / "experiencias.pdf"))
        trechos = []

        def registrar(texto, _matriz, _posicao, fonte, _tamanho):
            if texto.strip() and fonte:
                trechos.append((texto, fonte.get("/BaseFont")))

        texto = pdf.pages[0].extract_text(visitor_text=registrar)
        self.assertIn(("Triagem de recicláveis | Cooperativa Exemplo\n", "/Helvetica-Bold"), trechos)
        self.assertIn("Cooperativa ou associação · jul/2022 - 2025", texto)
        self.assertIn("Voluntariado · início em 2021", texto)
        self.assertIn("Separei papel e plástico antes da retirada.", texto)

    def test_catalogo_tem_dez_cargos_e_onze_experiencias(self):
        self.assertEqual(len(CARGOS), 10)
        self.assertEqual(len(PRESETS), 11)
        self.assertIn("Coleta e triagem de recicláveis", PRESETS)
        for cargo, habilidades in CARGOS.items():
            with self.subTest(cargo=cargo):
                self.assertTrue(habilidades)
                self.assertEqual(habilidades_do_cargo(cargo.upper()), habilidades)
        self.assertTrue(all(len(tarefas) >= 3 for tarefas in PRESETS.values()))
        self.assertEqual(habilidades_do_cargo("Cargo digitado"), ())

    def test_perfil_automatico_combina_dados_preenchidos(self):
        pessoa = Candidato(nome="Marta Oliveira", objetivo="Auxiliar de cozinha",
                           experiencias="Apoio no preparo de refeições | Cozinha do Ipê\n- Separei ingredientes.",
                           competencias="Porcionamento de ingredientes\nHigienização de utensílios",
                           cursos="Boas práticas na manipulação de alimentos",
                           resumo="Apresentação antiga")
        texto = pessoa.perfil_profissional
        self.assertIn("apoio no preparo de refeições (Cozinha do Ipê)", texto)
        self.assertIn("como auxiliar de cozinha para aplicar minhas habilidades em porcionamento", texto)
        self.assertIn("curso Boas práticas na manipulação de alimentos", texto)
        self.assertNotIn(pessoa.resumo, texto)
        pdf = PdfReader(gerar_curriculo(pessoa, self.raiz / "perfil.pdf"))
        pdf_texto = pdf.pages[0].extract_text()
        self.assertIn("PERFIL PROFISSIONAL", pdf_texto)
        self.assertNotIn("OBJETIVO", pdf_texto)
        self.assertIn("Cozinha do Ipê", pdf_texto)

    def test_perfil_com_poucos_dados_e_compatibilidade(self):
        self.assertEqual(Candidato().perfil_profissional, "")
        self.assertEqual(Candidato(objetivo="Auxiliar de cozinha").perfil_profissional,
                         "Busco uma oportunidade como auxiliar de cozinha.")
        self.assertEqual(Candidato(resumo="Apresentação salva.").perfil_profissional, "Apresentação salva.")
        self.assertEqual(Candidato(competencias="Organização de materiais").perfil_profissional,
                         "Habilidades em organização de materiais.")

    def test_experiencia_com_contexto_e_sem_local_ou_datas(self):
        atividade = "Coleta e triagem de recicláveis"
        tarefas = "Separação de papel e plástico."
        self.assertEqual(formatar_experiencia(
            atividade, "", "", tarefas, contexto="Trabalho por conta própria",
        ), f"{atividade} | Trabalho por conta própria\n- {tarefas}")
        self.assertEqual(formatar_experiencia(atividade, "", "", tarefas), f"{atividade}\n- {tarefas}")


if __name__ == "__main__":
    unittest.main()
