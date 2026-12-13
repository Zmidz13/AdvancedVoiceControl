# Local, synthetic speech only. This test never executes the recognised commands.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$previous = $env:AVC_WINDOW_FIXTURES
$fixtures = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString()))
$env:AVC_WINDOW_FIXTURES = $fixtures.FullName
$speaker = [System.Speech.Synthesis.SpeechSynthesizer]::new()
Push-Location "$PSScriptRoot\.."
try {
    $speaker.SelectVoice('Microsoft Helia')
    $format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(16000,16,1)
    $i = 0
    foreach ($phrase in 'Fechar Brave','Minimizar janela','Fecha o Brave','Minimiza a janela','Sim','Maximizar janela','Restaurar janela','Foca o Brave','Fechar o Brave') {
        $i++
        $output = [IO.MemoryStream]::new()
        try {
            $speaker.SetOutputToAudioStream($output,$format)
            $speaker.Speak($phrase)
            $speaker.SetOutputToNull()
            [IO.File]::WriteAllBytes((Join-Path $fixtures.FullName "pt$i.pcm"),$output.ToArray())
        } finally { $output.Dispose() }
    }
    cargo test --offline --locked -p avc-desktop speech_to_window_plans -- --ignored
    if ($LASTEXITCODE) { throw 'Portuguese voice test failed' }
} finally {
    $speaker.Dispose()
    $env:AVC_WINDOW_FIXTURES = $previous
    Pop-Location
    Get-ChildItem -LiteralPath $fixtures.FullName -Filter 'pt?.pcm' -File | Remove-Item
    Remove-Item -LiteralPath $fixtures.FullName
}
