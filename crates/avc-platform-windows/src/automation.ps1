$ErrorActionPreference = 'Stop'
$mode = $env:AVC_OPERATION
if ($mode -eq 'speak') {
    Add-Type -AssemblyName System.Speech
    $voice = [System.Speech.Synthesis.SpeechSynthesizer]::new()
    try { $voice.Speak($env:AVC_RESPONSE) } finally { $voice.Dispose() }
    exit 0
}
if ($mode -in 'dark','light') {
    $path = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
    $value = [int]($mode -eq 'light')
    foreach ($key in 'AppsUseLightTheme','SystemUsesLightTheme') {
        if ((Get-ItemPropertyValue $path $key) -ne $value) {
            Set-ItemProperty $path $key $value
        }
        if ((Get-ItemPropertyValue $path $key) -ne $value) { exit 1 }
    }
    exit 0
}
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type 'using System; using System.Runtime.InteropServices; public class Focus { [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); }'
$hwnd = [Focus]::GetForegroundWindow()
if ($hwnd.ToInt64() -ne [long]$env:AVC_WINDOW) { exit 1 }
$root = [Windows.Automation.AutomationElement]::FromHandle($hwnd)
$browserId = $root.Current.ProcessId
if ($browserId -ne [int]$env:AVC_PROCESS) { exit 1 }
function Test-BoundWindow {
    if ([Focus]::GetForegroundWindow() -ne $hwnd) { return $false }
    return [Windows.Automation.AutomationElement]::FromHandle($hwnd).Current.ProcessId -eq $browserId
}
if ($mode -eq 'button') {
    $label = $env:AVC_RESPONSE
    if ([string]::IsNullOrWhiteSpace($label)) { exit 1 }
    $byType = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty,[Windows.Automation.ControlType]::Button)
    $buttons = @($root.FindAll([Windows.Automation.TreeScope]::Descendants,$byType) | Where-Object {
        $_.Current.Name -eq $label -and $_.Current.IsEnabled -and !$_.Current.IsOffscreen
    })
    if ($buttons.Count -ne 1 -or !(Test-BoundWindow)) { exit 1 }
    $button = $buttons[0]
    if ($button.Current.Name -ne $label -or $button.Current.IsOffscreen -or !$button.Current.IsEnabled -or !(Test-BoundWindow)) { exit 1 }
    $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    exit 0
}
if ((Get-Process -Id $browserId).ProcessName -notin 'chrome','brave','msedge','firefox') { exit 1 }
function Find-ControlType($element,$type) {
    $condition = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::ControlTypeProperty,$type)
    $element.FindAll([Windows.Automation.TreeScope]::Descendants,$condition)
}
function Get-BrowserTabs {
    foreach ($tab in (Find-ControlType $root ([Windows.Automation.ControlType]::TabItem))) {
        if ($tab.Current.ProcessId -ne $browserId) { continue }
        $parent = [Windows.Automation.TreeWalker]::ControlViewWalker.GetParent($tab)
        $valid = $false
        while ($parent -and !$parent.Equals($root)) {
            if ($parent.Current.ControlType -eq [Windows.Automation.ControlType]::Document) { $valid=$false; break }
            if ($parent.Current.ControlType -eq [Windows.Automation.ControlType]::Tab) { $valid=$true }
            $parent = [Windows.Automation.TreeWalker]::ControlViewWalker.GetParent($parent)
        }
        if ($valid -and $parent) { $tab }
    }
}
function Get-TabTitle($item) {
    return ($item.Current.Name -replace ' [–-] (Utilização de memória|Memory usage|Uso de memoria|Speichernutzung|Utilisation de la mémoire) [–-] .+$','')
}
function Test-TabTitle($title) {
    $expected = $env:AVC_RESPONSE
    if ([string]::IsNullOrWhiteSpace($expected)) { return $false }
    return $title -eq $expected -or $title.StartsWith("$expected - ",[StringComparison]::OrdinalIgnoreCase)
}
$pattern = [Windows.Automation.SelectionItemPattern]::Pattern
$tabs = @(Get-BrowserTabs)
$targets = @($tabs | Where-Object {
    $item = $_
    switch ($mode) {
        chatgpt { (Get-TabTitle $item) -match '^ChatGPT( - .+)?$' }
        closeX { (Get-TabTitle $item) -match '^(?!ChatGPT)(X|.+ / X)$' }
        selectNamed { Test-TabTitle (Get-TabTitle $item) }
        closeNamed { Test-TabTitle (Get-TabTitle $item) }
        current { $item.GetCurrentPattern($pattern).Current.IsSelected }
    }
})
if ($targets.Count -ne 1 -or !(Test-BoundWindow)) { exit 1 }
$target = $targets[0]
if ($mode -in 'chatgpt','selectNamed') {
    $selection = $target.GetCurrentPattern($pattern)
    if (!(Test-BoundWindow)) { exit 1 }
    if (!$selection.Current.IsSelected) { $selection.Select() }
    Start-Sleep -Milliseconds 180
    if (!$selection.Current.IsSelected) { exit 1 }
} else {
    $buttons = @(Find-ControlType $target ([Windows.Automation.ControlType]::Button) | Where-Object { $_.Current.Name -match '^(Close|Close tab|Fechar|Fechar separador|Fechar guia|Cerrar pestaña)$' })
    if ($buttons.Count -ne 1 -or $tabs.Count -lt 2 -or !(Test-BoundWindow)) { exit 1 }
    if ($mode -eq 'closeNamed' -and !(Test-TabTitle (Get-TabTitle $target))) { exit 1 }
    if ($mode -eq 'closeX' -and (Get-TabTitle $target) -notmatch '^(?!ChatGPT)(X|.+ / X)$') { exit 1 }
    if ($mode -eq 'current' -and !$target.GetCurrentPattern($pattern).Current.IsSelected) { exit 1 }
    if (!(Test-BoundWindow)) { exit 1 }
    $buttons[0].GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    Start-Sleep -Milliseconds 350
    $after = @(Get-BrowserTabs)
    if ($after.Count -ne ($tabs.Count - 1) -or $after -contains $target) { exit 1 }
}
exit 0
