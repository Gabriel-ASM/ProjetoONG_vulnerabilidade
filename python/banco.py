"""Repositório Excel local, sem exigir Microsoft Excel instalado."""
import os
import shutil
import tempfile
from contextlib import contextmanager
from dataclasses import asdict, fields
from pathlib import Path
from uuid import uuid4
from xml.etree.ElementTree import ParseError
from zipfile import BadZipFile
from dominio import Candidato


def pasta_dados():
    base = os.environ.get("ONG_DADOS")
    return Path(base) if base else Path(os.environ.get("LOCALAPPDATA", Path.home())) / "CurriculoSolidario"


class Repositorio:
    def __init__(self, caminho=None):
        self.caminho = Path(caminho) if caminho else pasta_dados() / "candidatos.xlsx"
        self.colunas = [f.name for f in fields(Candidato)]
        self.aviso_backup = None

    @property
    def caminho_backup(self):
        return self.caminho.with_suffix(".backup.xlsx")

    @contextmanager
    def _bloqueio(self):
        self.caminho.parent.mkdir(parents=True, exist_ok=True)
        arquivo = self.caminho.with_suffix(".lock")
        with open(arquivo, "a+b") as stream:
            stream.seek(0)
            if not stream.read(1):
                stream.write(b"0")
                stream.flush()
            stream.seek(0)
            try:
                if os.name == "nt":
                    import msvcrt
                    msvcrt.locking(stream.fileno(), msvcrt.LK_NBLCK, 1)
                else:
                    import fcntl
                    fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError as exc:
                raise ValueError("Outro atendimento está salvando. Tente novamente.") from exc
            try:
                yield
            finally:
                stream.seek(0)
                if os.name == "nt":
                    msvcrt.locking(stream.fileno(), msvcrt.LK_UNLCK, 1)
                else:
                    fcntl.flock(stream, fcntl.LOCK_UN)

    def listar(self, pesquisa=""):
        pessoas = self._ler(self.caminho, aceitar_ausente=True)
        return sorted(
            (p for p in pessoas if pesquisa.casefold() in p.nome.casefold()),
            key=lambda p: p.nome.casefold(),
        )

    def _ler(self, caminho, aceitar_ausente=False):
        from openpyxl import load_workbook
        from openpyxl.utils.exceptions import InvalidFileException

        try:
            with caminho.open("rb") as arquivo:
                wb = load_workbook(arquivo, read_only=True, data_only=False)
                try:
                    pessoas = self._ler_pessoas(wb)
                finally:
                    wb.close()
        except FileNotFoundError as exc:
            if aceitar_ausente:
                return []
            raise ValueError("A cópia selecionada não foi encontrada.") from exc
        except OSError as exc:
            raise ValueError("Não foi possível ler a planilha. Feche-a no Excel e confira as permissões da pasta.") from exc
        except (BadZipFile, ParseError, InvalidFileException, KeyError, ValueError) as exc:
            raise ValueError("Planilha inválida ou danificada. Em Dados e cópias de segurança, escolha uma cópia válida para restaurar.") from exc
        return pessoas

    def _ler_pessoas(self, wb):
        if "Pessoas" not in wb.sheetnames:
            raise ValueError("Aba Pessoas ausente.")
        linhas = wb["Pessoas"].iter_rows()
        if [c.value for c in next(linhas, ())] != self.colunas:
            raise ValueError("Cabeçalho inválido.")
        pessoas, ids = [], set()
        for linha in linhas:
            if any(c.value is not None for c in linha):
                if len(linha) != len(self.colunas) or any(c.data_type == "f" for c in linha):
                    raise ValueError("Colunas ou células inválidas.")
                pessoa = Candidato(**dict(zip(self.colunas, [str(c.value) if c.value is not None else "" for c in linha])))
                if not pessoa.id or pessoa.id in ids:
                    raise ValueError("Identificador ausente ou repetido.")
                ids.add(pessoa.id)
                pessoas.append(pessoa)
        return pessoas

    def _gravar(self, pessoas):
        from openpyxl import Workbook
        from openpyxl.styles import Alignment, Font, PatternFill

        wb = Workbook()
        ws = wb.active
        ws.title = "Pessoas"
        ws.append(self.colunas)
        for pessoa in pessoas:
            ws.append(list(asdict(pessoa).values()))
            for celula in ws[ws.max_row]:
                celula.data_type = "s"
                celula.number_format = "@"
                celula.alignment = Alignment(vertical="top", wrap_text=True)
        ws.freeze_panes = "B2"
        ws.auto_filter.ref = ws.dimensions
        for celula in ws[1]:
            celula.font = Font(color="FFFFFF", bold=True)
            celula.fill = PatternFill("solid", fgColor="164E63")
            ws.column_dimensions[celula.column_letter].width = 28
        fd, temporario = tempfile.mkstemp(suffix=".xlsx", dir=self.caminho.parent)
        os.close(fd)
        copia = None
        self.aviso_backup = None
        try:
            wb.save(temporario)
            if self.caminho.exists():
                copia = self.caminho.with_name(f"{self.caminho.stem}.recuperacao-{uuid4()}.xlsx")
                shutil.copy2(self.caminho, copia)
            os.replace(temporario, self.caminho)
            if copia:
                try:
                    os.replace(copia, self.caminho_backup)
                except OSError:
                    self.aviso_backup = copia
        except PermissionError as exc:
            raise ValueError("Feche a planilha no Excel, confira as permissões da pasta e tente novamente.") from exc
        finally:
            wb.close()
            Path(temporario).unlink(missing_ok=True)
            if copia and self.aviso_backup is None:
                copia.unlink(missing_ok=True)

    def salvar(self, pessoa, original=None):
        pessoa.validar()
        with self._bloqueio():
            self.aviso_backup = None
            pessoas = self.listar()
            if pessoa.id:
                self._conferir_versao(pessoas, pessoa.id, original)
                if asdict(pessoa) == original:
                    return pessoa.id
            identificador = pessoa.id or str(uuid4())
            nova = Candidato(**{**asdict(pessoa), "id": identificador})
            self._gravar([p for p in pessoas if p.id != identificador] + [nova])
            pessoa.id = identificador
        return pessoa.id

    def _conferir_versao(self, pessoas, identificador, original):
        atual = next((p for p in pessoas if p.id == identificador), None)
        if atual is None:
            raise ValueError("Este cadastro foi excluído. Volte à busca para consultar a lista atual.")
        if original is not None and asdict(atual) != original:
            raise ValueError("Este cadastro foi alterado em outra janela. A versão salva foi preservada. Consulte a versão atual antes de editar novamente.")

    def excluir(self, identificador, original=None):
        with self._bloqueio():
            pessoas = self.listar()
            self._conferir_versao(pessoas, identificador, original)
            self._gravar([p for p in pessoas if p.id != identificador])

    def copiar(self, destino):
        destino = Path(destino)
        if destino.resolve() in (self.caminho.resolve(), self.caminho_backup.resolve()):
            raise ValueError("Escolha outro arquivo para guardar a cópia de segurança.")
        with self._bloqueio():
            self._ler(self.caminho)
            return shutil.copy2(self.caminho, destino)

    def restaurar(self, origem):
        origem = Path(origem)
        with self._bloqueio():
            if origem.resolve() == self.caminho.resolve():
                raise ValueError("Selecione uma cópia diferente da planilha atual.")
            fd, temporario = tempfile.mkstemp(suffix=".xlsx", dir=self.caminho.parent)
            os.close(fd)
            preservada = None
            try:
                shutil.copyfile(origem, temporario)
                self._ler(Path(temporario))
                if self.caminho.exists():
                    preservada = self.caminho.with_name(f"{self.caminho.stem}.antes-da-restauracao-{uuid4()}.xlsx")
                    shutil.copy2(self.caminho, preservada)
                os.replace(temporario, self.caminho)
            except OSError as exc:
                if preservada:
                    preservada.unlink(missing_ok=True)
                raise ValueError("Não foi possível restaurar a cópia. Confira os arquivos e feche a planilha no Excel.") from exc
            finally:
                Path(temporario).unlink(missing_ok=True)
            return preservada

    def importar_sqlite(self, origem):
        """Importa para uma base vazia, sem alterar o arquivo original."""
        import sqlite3

        with self._bloqueio():
            if self.listar():
                raise ValueError("Importe a base antiga antes de criar novos cadastros.")
            try:
                conexao = sqlite3.connect(Path(origem).resolve().as_uri() + "?mode=ro", uri=True)
                conexao.row_factory = sqlite3.Row
                try:
                    linhas = conexao.execute("SELECT * FROM candidatos").fetchall()
                finally:
                    conexao.close()
            except sqlite3.Error as exc:
                raise ValueError("Não foi possível ler os cadastros. Selecione uma base SQLite da versão antiga.") from exc
            pessoas = []
            invalidos = 0
            for linha in linhas:
                dados = dict(linha)
                def valor(chave):
                    return str(dados.get(chave) or "")
                pessoa = Candidato(id=str(uuid4()), nome=valor("nome_completo"),
                    telefone=valor("telefone"), email=valor("email"),
                    formacao=valor("formacao_academica"), cursos=valor("cursos"),
                    competencias=valor("competencias"), experiencias=valor("experiencias_profissionais"))
                try:
                    pessoa.validar()
                except ValueError:
                    invalidos += 1
                pessoas.append(pessoa)
            if invalidos:
                raise ValueError(f"{invalidos} cadastro(s) precisam de correção na base antiga. Confira nome, e-mail e tamanho dos campos antes de importar novamente.")
            if not pessoas:
                return 0
            self._gravar(pessoas)
            return len(pessoas)
