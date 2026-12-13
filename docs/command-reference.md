# Command reference

The local parser is intentionally conservative. It handles common, unambiguous commands first. More complex phrasing may be passed to the optional structured-intent provider. Exact support is version-dependent; this page is updated alongside tested implementations.

[Coverage and gaps](desktop-coverage.md) · [Shortcut definitions](../crates/avc-core/src/shortcuts.tsv)

## Window and accessibility commands

| Say | Effect |
|---|---|
| Minimizar janela | Minimize the window active at push-to-talk start |
| Maximiza o Brave | Maximize a matching window |
| Restaura o Brave | Restore a named window |
| Foca o Brave | Bring a named window forward |
| Fechar Brave | Request confirmation for a single Brave window |
| Volume a 30% | Set the playback endpoint level |
| Mostra os números | Label uniquely named visible buttons on the primary display |
| Clica no botão Guardar | Ask to invoke the visible button named Guardar |
| Amplia o número três | Subdivide cell 3 in an existing grid |
| Escreve Olá mundo | Preview one line of Unicode text for confirmation |
| Abre a pasta documentos | Request the Windows Documents folder |
| Vai ao separador YouTube | Select a uniquely matching tab |

## Other command families

| Family | Example (PT-PT) | Intended action |
|---|---|---|
| Applications | abre o Discord | Launch an allowlisted application |
| Volume | aumenta o volume | Increase system volume |
| Volume | diminui o volume | Decrease system volume |
| Volume | silencia | Toggle mute |
| Browser | abre uma nova aba | Open a browser tab |
| Browser | separador seguinte | Move to next tab |
| Browser | separador anterior | Move to previous tab |
| Browser | vai para o separador 3 | Select a numbered tab |
| Scrolling | rola para baixo | Scroll the active window |
| Cancellation | para | Cancel the active plan |
| Browser | vai ao ChatGPT | Select one accessible matching tab |
| Browser | fecha o separador do X | Ask before closing one matching tab |
| Grid | mostra a grelha | Show nine cells for up to 30 seconds |
| Grid | clica no número 3 | Click the cell centre if the foreground window still owns it |
| Appearance | ativa o modo escuro | Change Windows light-theme preferences, which may require signing in again |

English and Spanish aliases are being added in parallel. Local commands should remain deterministic and should not require an API key.

## Safety-sensitive actions

Sending a message, deleting a file, closing an unsaved document, shutting down or restarting the machine, and changing security settings are not treated as ordinary low-risk actions. They require a separate confirmation path or remain unavailable until one is implemented.
