param([string]$Python = 'python')

$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $modulosOpcionais = @(
        'numpy', 'pandas', 'scipy', 'matplotlib', 'lxml', 'IPython', 'pytest',
        'PIL.AvifImagePlugin', 'PIL._avif', 'PIL.WebPImagePlugin', 'PIL._webp',
        'PIL.ImageCms', 'PIL._imagingcms',
        'ssl', '_ssl', '_hashlib'
    )
    $exclusoes = foreach ($modulo in $modulosOpcionais) { '--exclude-module'; $modulo }
    & $Python -m PyInstaller --noconfirm --clean --onedir --windowed --noupx @exclusoes --name CurriculoSolidario --distpath ../dist main.py
    if ($LASTEXITCODE -ne 0) { throw 'Falha ao gerar executável.' }
    Copy-Item -LiteralPath '../docs/LEIA-ME.txt' -Destination '../dist/CurriculoSolidario/LEIA-ME.txt'
    $zipTemporario = '../dist/CurriculoSolidario-Windows.tmp.zip'
    $zipFinal = '../dist/CurriculoSolidario-Windows.zip'
    @'
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

pasta = Path(sys.argv[2])
with ZipFile(sys.argv[1], "w", ZIP_DEFLATED, compresslevel=9) as zip:
    for arquivo in [pasta, *sorted(pasta.rglob("*"))]:
        zip.write(arquivo, arquivo.relative_to(pasta.parent))
'@ | & $Python - $zipTemporario '../dist/CurriculoSolidario'
    if ($LASTEXITCODE -ne 0) { throw 'Falha ao compactar a distribuição.' }
    & $Python -c 'import sys, zipfile; sys.exit(zipfile.ZipFile(sys.argv[1]).testzip() is not None)' $zipTemporario
    if ($LASTEXITCODE -ne 0) { throw 'Falha ao verificar o ZIP da distribuição.' }
    & $Python -c 'import os, sys; os.replace(sys.argv[1], sys.argv[2])' $zipTemporario $zipFinal
    if ($LASTEXITCODE -ne 0) { throw 'Falha ao publicar o ZIP da distribuição.' }
} finally {
    Pop-Location
}
