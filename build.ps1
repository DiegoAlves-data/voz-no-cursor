$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --release
if ($LASTEXITCODE) { throw "Compilação interrompida" }
New-Item -ItemType Directory -Force portable | Out-Null
$base = 'https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84'
foreach ($entry in @{'en-es-it-pt.tzf.gz'='modelo.tzf'; 'silero_vad.onnx.gz'='silero.onnx'}.GetEnumerator()) {
  Invoke-WebRequest "$base/models/$($entry.Key)" -OutFile model.gz
  $source = [IO.File]::OpenRead("$pwd/model.gz")
  $gzip = [IO.Compression.GZipStream]::new($source,[IO.Compression.CompressionMode]::Decompress)
  $dest = [IO.File]::Create("$pwd/portable/$($entry.Value)")
  try { $gzip.CopyTo($dest) } finally { $dest.Dispose(); $gzip.Dispose(); $source.Dispose() }
}
Invoke-WebRequest "$base/LICENSE" -OutFile portable/LICENSE-TinyASR.txt
Invoke-WebRequest 'https://raw.githubusercontent.com/snakers4/silero-vad/master/LICENSE' -OutFile portable/LICENSE-Silero.txt
Copy-Item target/release/voz-no-cursor.exe,README.md,LICENSE,Iniciar.cmd,Enviar-ao-Codex.cmd,Criar-atalhos.vbs portable/
./portable/voz-no-cursor.exe --self-test
if ($LASTEXITCODE) { throw 'Falha no autoteste' }
Compress-Archive -Path portable/* -Force -DestinationPath Voz-no-Cursor-Windows-x64.zip
