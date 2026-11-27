import sys
import tkinter as tk
from interface import Aplicacao


def verificar_pacote():
    import sqlite3
    import tempfile
    from dataclasses import asdict
    from io import BytesIO
    from pathlib import Path
    from banco import Repositorio
    from curriculo import curriculo_em_memoria, gerar_curriculo, preparar_foto
    from dominio import Candidato, MODELOS_PDF
    from PIL import Image
    from previa_windows import renderizar_pagina

    with tempfile.TemporaryDirectory() as pasta:
        raiz = Path(pasta)
        repositorio = Repositorio(raiz / "teste.xlsx")
        pessoa = Candidato(nome="Pessoa de teste", competencias="Organização")
        repositorio.salvar(pessoa)
        assert repositorio.listar()[0].nome == pessoa.nome
        original = asdict(pessoa)
        pessoa.nome = "Cadastro atualizado"
        repositorio.salvar(pessoa, original=original)
        assert repositorio.listar()[0].nome == pessoa.nome
        repositorio.restaurar(repositorio.caminho_backup)
        pessoa = repositorio.listar()[0]
        assert asdict(pessoa) == original

        antiga = raiz / "candidatos.db"
        with sqlite3.connect(antiga, autocommit=True) as conexao:
            conexao.execute("CREATE TABLE candidatos (nome_completo TEXT)")
            conexao.execute("INSERT INTO candidatos VALUES ('Pessoa da base antiga')")
        conexao.close()
        migracao = Repositorio(raiz / "migracao.xlsx")
        assert migracao.importar_sqlite(antiga) == 1
        assert migracao.listar()[0].nome == "Pessoa da base antiga"

        fonte = Image.new("RGB", (160, 120), "#155451")
        exif = fonte.getexif()
        exif[274] = 6
        jpg, png = raiz / "retrato.jpg", raiz / "retrato.png"
        fonte.save(jpg, exif=exif)
        fonte.save(png)
        for origem in (jpg, png):
            with Image.open(BytesIO(preparar_foto(origem))) as retrato:
                assert retrato.size == (450, 600) and not retrato.getexif()
        foto = preparar_foto(jpg)
        pessoa.experiencias = "Tarefa fictícia com texto suficiente para testar a quebra de página.\n" * 90
        for modelo in MODELOS_PDF:
            destino = raiz / f"{modelo}.pdf"
            gerar_curriculo(pessoa, destino, modelo, foto)
            assert destino.read_bytes().startswith(b"%PDF")
            total, imagem = renderizar_pagina(curriculo_em_memoria(pessoa, modelo, foto), 1)
            assert total > 1 and imagem.startswith(b"\x89PNG")


def main():
    janela = tk.Tk()
    Aplicacao(janela)
    # Verifica também o executável empacotado, sem dados de pessoas.
    if "--smoke-test" in sys.argv:
        verificar_pacote()
        janela.after(500, janela.destroy)
    janela.mainloop()


if __name__ == "__main__":
    main()
