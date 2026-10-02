import tkinter as tk

import banco
import interface


# =========================================================
# INICIALIZAÇÃO
# =========================================================

banco.criar_banco()


janela = tk.Tk()

janela.title(
    "Sistema de Cadastro de Indivíduos"
)

janela.geometry(
    "600x550"
)


interface.tela_inicial(
    janela
)


janela.mainloop()