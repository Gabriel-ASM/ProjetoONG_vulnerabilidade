"""Rasteriza o PDF localmente pelo visualizador nativo do Windows."""
from base64 import b64encode
from os import environ
from pathlib import Path
from subprocess import CREATE_NO_WINDOW, SubprocessError, run


_RENDERIZAR = r"""
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Data.Pdf.PdfDocument, Windows.Data.Pdf, ContentType=WindowsRuntime]
$null = [Windows.Data.Pdf.PdfPageRenderOptions, Windows.Data.Pdf, ContentType=WindowsRuntime]
$null = [Windows.Storage.Streams.InMemoryRandomAccessStream, Windows.Storage.Streams, ContentType=WindowsRuntime]
$null = [Windows.Graphics.Imaging.BitmapEncoder, Windows.Graphics.Imaging, ContentType=WindowsRuntime]

$asTask = [System.WindowsRuntimeSystemExtensions].GetMethods().Where({
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1
})
$asOperation = $asTask.Where({ $_.IsGenericMethod -and $_.GetGenericArguments().Count -eq 1 })[0]
$asAction = $asTask.Where({ -not $_.IsGenericMethod })[0]

$entrada = [System.IO.MemoryStream]::new()
[Console]::OpenStandardInput().CopyTo($entrada)
$entrada.Position = 0
$pdfStream = [System.IO.WindowsRuntimeStreamExtensions]::AsRandomAccessStream($entrada)
$operacao = [Windows.Data.Pdf.PdfDocument]::LoadFromStreamAsync($pdfStream)
$documento = $asOperation.MakeGenericMethod([Windows.Data.Pdf.PdfDocument]).Invoke($null, @($operacao)).GetAwaiter().GetResult()
$pagina = $documento.GetPage(__PAGINA__)
$imagem = [Windows.Storage.Streams.InMemoryRandomAccessStream]::new()
$opcoes = [Windows.Data.Pdf.PdfPageRenderOptions]::new()
$opcoes.DestinationWidth = 1280
$opcoes.BitmapEncoderId = [Windows.Graphics.Imaging.BitmapEncoder]::PngEncoderId
$null = $asAction.Invoke($null, @($pagina.RenderToStreamAsync($imagem, $opcoes))).GetAwaiter().GetResult()
$saida = [Console]::OpenStandardOutput()
$total = [BitConverter]::GetBytes([int]$documento.PageCount)
$saida.Write($total, 0, $total.Length)
[System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($imagem.GetInputStreamAt(0)).CopyTo($saida)
$saida.Flush()
"""


def renderizar_pagina(pdf, pagina):
    powershell = Path(environ.get("SystemRoot", r"C:\Windows")) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    script = _RENDERIZAR.replace("__PAGINA__", str(int(pagina)))
    comando = b64encode(script.encode("utf-16-le")).decode("ascii")
    try:
        processo = run(
            [str(powershell), "-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", comando],
            input=pdf, capture_output=True, check=True, timeout=12, creationflags=CREATE_NO_WINDOW,
        )
    except (OSError, SubprocessError) as erro:
        raise RuntimeError("Não foi possível renderizar a prévia do PDF.") from erro
    total = int.from_bytes(processo.stdout[:4], "little")
    png = processo.stdout[4:]
    if not 0 <= pagina < total or not png.startswith(b"\x89PNG\r\n\x1a\n"):
        raise RuntimeError("O Windows retornou uma imagem de prévia inválida.")
    return total, png
