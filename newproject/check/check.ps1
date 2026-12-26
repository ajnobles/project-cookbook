# check.ps1 - is this Windows computer ready to run newproject? Reports only; installs nothing.
#
#     newproject\check\check   (check.cmd: runs this, asking first if Windows blocks PowerShell scripts)
#     powershell -File newproject\check\check.ps1   (works only if your script policy allows it)
#
# newproject comes in two versions that do the same job; either one is enough:
#   Python (newproject\python\newproject.py) needs Python.
#   TypeScript (newproject\ts\cli.ts) needs Node.js.
# The minimum versions are in shared\versions.json.
# Then each version found runs "--check" to check config.json and its paths.
# check.sh does the same on macOS and Linux; keep the two in step.

$newproject = Split-Path $PSScriptRoot -Parent   # the newproject folder, one up
. (Join-Path (Split-Path $newproject -Parent) 'shared\versions.ps1')
$failed = $false

function Get-Version($exe, [string[]]$arguments) {
    # Returns "3.13.1" or "", without failing when the program is missing or broken
    try { $out = & $exe @arguments 2>$null } catch { return "" }
    if ($LASTEXITCODE -ne 0) { return "" }
    $m = [regex]::Match("$out", '(\d+)\.(\d+)\.(\d+)')
    if ($m.Success) { return $m.Value } else { return "" }
}

Write-Output "Programs"

# Python: the py launcher first, then python (which may be the Microsoft Store placeholder)
$python = $null
$pyVersion = ""
foreach ($try in @(@('py', '-3'), @('python'))) {
    if (-not (Get-Command $try[0] -ErrorAction SilentlyContinue)) { continue }
    $rest = @($try | Select-Object -Skip 1)
    $pyVersion = Get-Version $try[0] ($rest + @('--version'))
    if ($pyVersion) { $python = $try; break }
}
if (-not $python) {
    Write-Output "  missing  Python (only needed for the Python version)"
} elseif (-not (Test-MinimumVersion newproject python $pyVersion)) {
    Write-Output "  too old  Python $pyVersion (the Python version needs $(Get-MinimumText newproject python))"
    $python = $null
} else {
    Write-Output "  ok       Python $pyVersion"
}

$node = $null
$nodeVersion = ""
if (Get-Command node -ErrorAction SilentlyContinue) { $nodeVersion = Get-Version 'node' @('--version') }
if (-not $nodeVersion) {
    Write-Output "  missing  Node.js (only needed for the TypeScript version)"
} else {
    if (Test-MinimumVersion newproject node $nodeVersion) {
        Write-Output "  ok       Node.js $nodeVersion"
        $node = 'node'
    } else {
        Write-Output "  too old  Node.js $nodeVersion (the TypeScript version needs $(Get-MinimumText newproject node))"
    }
}

if (-not $python -and -not $node) {
    Write-Output ""
    Write-Output "Neither version of newproject can run. Install either one:"
    Write-Output "  Python $(Get-MinimumText newproject python)   https://www.python.org/downloads/"
    Write-Output "  Node.js $(Get-MinimumText newproject node) (the LTS is fine)   https://nodejs.org/"
    exit 1
}

if ($python) {
    Write-Output ""
    Write-Output "Python version (py newproject\python\newproject.py)"
    $rest = @($python | Select-Object -Skip 1)
    & $python[0] @rest '-B' (Join-Path $newproject 'python\newproject.py') '--check'
    if ($LASTEXITCODE -ne 0) { $failed = $true }
}
if ($node) {
    Write-Output ""
    Write-Output "TypeScript version (node newproject\ts\cli.ts)"
    & node (Join-Path $newproject 'ts\cli.ts') '--check'
    if ($LASTEXITCODE -ne 0) { $failed = $true }
}

Write-Output ""
if ($failed) {
    Write-Output "Fix the problem above, then run this again."
    exit 1
}
Write-Output "All set."
exit 0
