# Periksa berkas rilis lalu buka image Linux. / Check the release files, then unpack the Linux image.
# Jalankan di folder tempat semua berkas rilis diunduh: .\siapkan-image.ps1
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$sums = @{}; Get-Content SHA256SUMS | ForEach-Object { $h, $n = $_ -split '\s+\*?', 2; $sums[$n] = $h }
function Test-Sum($name) {
    if ((Get-FileHash $name -Algorithm SHA256).Hash -ne $sums[$name]) { throw "Berkas rusak, unduh lagi / damaged, download again: $name" }
    "OK  $name"
}
Test-Sum 'aocsyslabs-boot.img'; Test-Sum 'aocsyslabs-linux.img.gz'
$r = [IO.File]::OpenRead((Join-Path $PSScriptRoot 'aocsyslabs-linux.img.gz'))
$z = New-Object IO.Compression.GZipStream($r, [IO.Compression.CompressionMode]::Decompress)
$w = [IO.File]::Create((Join-Path $PSScriptRoot 'aocsyslabs-linux.img'))
try { $z.CopyTo($w, 4MB) } finally { $w.Dispose(); $z.Dispose(); $r.Dispose() }
Test-Sum 'aocsyslabs-linux.img'
'Siap di-flash / ready to flash.'
