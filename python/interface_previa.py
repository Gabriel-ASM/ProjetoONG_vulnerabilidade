"""Visualização paginada do PDF dentro da revisão."""
import tkinter as tk
from io import BytesIO
from tkinter import ttk


def _preparar_pagina(pessoa, modelo, foto, pdf, numero):
    from PIL import Image
    from curriculo import curriculo_em_memoria
    from previa_windows import renderizar_pagina

    pdf = pdf if pdf is not None else curriculo_em_memoria(pessoa, modelo, foto)
    total, png = renderizar_pagina(pdf, numero)
    with Image.open(BytesIO(png)) as imagem:
        imagem.load()
    return pdf, total, imagem


class PreviaA4(ttk.Frame):
    def __init__(self, pai, executor, pessoa, modelo, foto):
        super().__init__(pai, style="Card.TFrame", padding=(12, 10))
        self.executor = executor
        self.pessoa = pessoa
        self.modelo = modelo
        self.foto = foto
        self.numero = 0
        self.total = 0
        self.pdf = None
        self.paginas = {}
        self.trabalho = None
        self.espera = None
        self.redesenho = None
        self.foto_tk = None
        self.ultima_imagem = None
        self.ultimo_tamanho = None

        barra = ttk.Frame(self, style="Surface.TFrame")
        barra.pack(fill="x", pady=(0, 7))
        self.anterior = ttk.Button(barra, text="‹", width=2, style="PreviewNav.TButton",
                                   command=lambda: self.ir_para(self.numero - 1))
        self.anterior.pack(side="left")
        self.contador = ttk.Label(barra, text="Página —", style="CardHint.TLabel")
        self.contador.pack(side="left", padx=6)
        self.proxima = ttk.Button(barra, text="›", width=2, style="PreviewNav.TButton",
                                  command=lambda: self.ir_para(self.numero + 1))
        self.proxima.pack(side="left")
        self.zoom = ttk.Combobox(barra, width=11, state="readonly",
                                 values=("Página inteira", "Largura", "100%", "150%"))
        self.zoom.current(1)
        self.zoom.pack(side="right")
        self.zoom.bind("<<ComboboxSelected>>", self.agendar_desenho)

        painel = ttk.Frame(self, style="Surface.TFrame")
        painel.pack(fill="both", expand=True)
        painel.columnconfigure(0, weight=1)
        painel.rowconfigure(0, weight=1)
        self.canvas = tk.Canvas(painel, background="#DCE6EB", highlightthickness=0, width=1, height=1)
        self.canvas.grid(row=0, column=0, sticky="nsew")
        vertical = ttk.Scrollbar(painel, orient="vertical", command=self.canvas.yview)
        horizontal = ttk.Scrollbar(painel, orient="horizontal", command=self.canvas.xview)
        vertical.grid(row=0, column=1, sticky="ns")
        horizontal.grid(row=1, column=0, sticky="ew")
        self.canvas.configure(yscrollcommand=vertical.set, xscrollcommand=horizontal.set)
        self.canvas.bind("<Configure>", self.agendar_desenho)
        self.canvas.bind("<MouseWheel>", lambda e: self.canvas.yview_scroll(-int(e.delta / 120), "units"))
        self.item = self.canvas.create_image(0, 0)
        self.estado = ttk.Label(self.canvas, background="#DCE6EB", style="Hint.TLabel",
                                justify="center", wraplength=260)
        self.tentar = ttk.Button(self.canvas, text="Tentar novamente", style="Secondary.TButton",
                                 command=self.solicitar)
        self.bind("<Destroy>", self.encerrar)
        self.atualizar_controles()

    def mostrar(self):
        if self.pdf is None and self.trabalho is None and self.espera is None:
            if self.modelo == "Com foto" and not self.foto:
                self.exibir_estado("Selecione uma foto para ver este modelo.")
            elif not self.pessoa.nome.strip():
                self.exibir_estado("Informe o nome para ver o currículo.")
            else:
                self.exibir_estado("Montando a página do currículo…")
                self.espera = self.after(160, self.solicitar)

    def exibir_estado(self, mensagem):
        self.estado.configure(text=mensagem)
        self.estado.place(relx=0.5, rely=0.43, anchor="center")

    def solicitar(self):
        self.espera = None
        self.tentar.place_forget()
        self.exibir_estado("Montando a página do currículo…")
        self.trabalho = self.executor.submit(
            _preparar_pagina, self.pessoa, self.modelo, self.foto, self.pdf, self.numero,
        )
        self.atualizar_controles()
        self.espera = self.after(60, self.verificar)

    def verificar(self):
        self.espera = None
        if not self.trabalho.done():
            self.espera = self.after(60, self.verificar)
            return
        trabalho, self.trabalho = self.trabalho, None
        try:
            self.pdf, self.total, imagem = trabalho.result()
        except ValueError as erro:
            self.exibir_estado(str(erro))
        except Exception:
            self.exibir_estado("O Windows não conseguiu montar a prévia. Você ainda pode gerar o PDF.")
            self.tentar.place(relx=0.5, rely=0.68, anchor="center")
        else:
            self.paginas[self.numero] = imagem
            if len(self.paginas) > 3:
                del self.paginas[next(iter(self.paginas))]
            self.estado.place_forget()
            self.desenhar()
        self.atualizar_controles()

    def ir_para(self, numero):
        if not 0 <= numero < self.total or self.trabalho is not None:
            return
        self.numero = numero
        self.tentar.place_forget()
        self.canvas.xview_moveto(0)
        self.canvas.yview_moveto(0)
        self.canvas.itemconfigure(self.item, state="hidden")
        self.atualizar_controles()
        if numero in self.paginas:
            self.estado.place_forget()
            self.desenhar()
        else:
            self.solicitar()

    def atualizar_controles(self):
        pronto = self.trabalho is None
        self.anterior.state(["!disabled" if pronto and self.numero > 0 else "disabled"])
        self.proxima.state(["!disabled" if pronto and self.numero + 1 < self.total else "disabled"])
        self.contador.configure(text=f"{self.numero + 1} / {self.total}" if self.total else "Página —")

    def agendar_desenho(self, _evento):
        if self.redesenho is not None:
            self.after_cancel(self.redesenho)
        self.redesenho = self.after(45, self.desenhar)

    def desenhar(self):
        self.redesenho = None
        imagem = self.paginas.get(self.numero)
        if imagem is None:
            return
        from PIL import Image, ImageTk

        largura, altura = self.canvas.winfo_width(), self.canvas.winfo_height()
        zoom = self.zoom.current()
        if zoom == 0:
            alvo = min(largura - 24, (altura - 24) * imagem.width / imagem.height)
        elif zoom == 1:
            alvo = largura - 24
        else:
            alvo = self.canvas.winfo_fpixels("210m") * (1 if zoom == 2 else 1.5)
        largura_pagina = max(1, round(alvo))
        altura_pagina = max(1, round(largura_pagina * imagem.height / imagem.width))
        tamanho = largura_pagina, altura_pagina
        if imagem is not self.ultima_imagem or tamanho != self.ultimo_tamanho:
            miniatura = imagem.resize(tamanho, Image.Resampling.LANCZOS)
            self.foto_tk = ImageTk.PhotoImage(miniatura, master=self.canvas)
            self.ultima_imagem, self.ultimo_tamanho = imagem, tamanho
        regiao = max(largura, largura_pagina + 24), max(altura, altura_pagina + 24)
        self.canvas.configure(scrollregion=(0, 0, *regiao))
        self.canvas.coords(self.item, regiao[0] // 2, regiao[1] // 2)
        self.canvas.itemconfigure(self.item, image=self.foto_tk, state="normal")

    def encerrar(self, evento):
        if evento.widget is not self:
            return
        for tarefa in (self.espera, self.redesenho):
            if tarefa is not None:
                self.after_cancel(tarefa)
        if self.trabalho is not None:
            self.trabalho.cancel()
