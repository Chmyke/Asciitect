# Fails when a program holds the test hooks of asciitect_app (feature test-hooks): the program
# that ships must never crash on purpose because a variable of the environment says so.
# The name of the variable they read is in the binary of a build that has them, and in no other.
param([Parameter(Mandatory)][string]$Path)
$ErrorActionPreference = 'Stop'
$hook = 'ASCIITECT_TEST_CRASH'
# Latin-1 maps each byte to one character, so an ASCII name is found at its byte offset.
$bytes = [IO.File]::ReadAllBytes($Path)
$text = [Text.Encoding]::GetEncoding(28591).GetString($bytes)
if ($text.Contains($hook)) {
    throw "$Path holds the test hooks ($hook): build it without the feature test-hooks."
}
Write-Output "No test hooks in $(Split-Path -Leaf $Path)"
