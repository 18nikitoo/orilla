# Respaldo: corre el mismo programa auxiliar (los .cs de esta carpeta) dentro de
# PowerShell, por si algo impide compilarlo o abrirlo como .exe. Gasta más memoria.
param([string]$Referencias, [Parameter(ValueFromRemainingArguments = $true)][string[]]$Resto = @())
$ErrorActionPreference = 'Stop'
$opciones = New-Object CodeDom.Compiler.CompilerParameters
$opciones.GenerateInMemory = $true
$opciones.CompilerOptions = '/codepage:65001 ' + (($Referencias.Split(';') | ForEach-Object { "/reference:`"$_`"" }) -join ' ')
Add-Type -Path (Get-ChildItem $PSScriptRoot -Filter *.cs).FullName -CompilerParameters $opciones
exit [OrillaPrograma]::Main($Resto)
