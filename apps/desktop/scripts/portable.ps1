# Zips a built AirQuiz into a copy that runs from any folder or USB stick.
#   ./portable.ps1 -Release ../../../target/release -Out AirQuiz-portable.zip
param(
    [Parameter(Mandatory)] [string] $Release,
    [Parameter(Mandatory)] [string] $Out
)
$ErrorActionPreference = 'Stop'

$exe = Join-Path $Release 'AirQuiz.exe'
if (-not (Test-Path $exe)) { throw "No AirQuiz.exe in $Release. Build it with the Tauri CLI first." }

$stage = Join-Path ([IO.Path]::GetTempPath()) ("airquiz-portable-" + [guid]::NewGuid())
$root = Join-Path $stage 'AirQuiz'
New-Item -ItemType Directory -Force (Join-Path $root 'AirQuizData') | Out-Null
try {
    Copy-Item $exe $root
    # GNU builds load WebView2 from this file; MSVC builds link it in.
    $loader = Join-Path $Release 'WebView2Loader.dll'
    if (Test-Path $loader) { Copy-Item $loader $root }
    Copy-Item (Join-Path $PSScriptRoot '../../../LICENSE') $root
    # The folder's presence is what keeps data next to the program.
    Set-Content (Join-Path $root 'AirQuizData/README.txt') -Encoding utf8 -Value `
        'Your quizzes and results are kept in this folder. Delete the folder to keep them in your user profile instead.'
    Compress-Archive -Path $root -DestinationPath $Out -Force
}
finally {
    Remove-Item -Recurse -Force $stage
}
