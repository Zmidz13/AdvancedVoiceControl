# Desktop controls and limitations

## What runs where

By default, the local parser handles common commands. Settings → AI offers an optional AI-first route. Saving the provider or preference takes effect immediately. With AI-first on, normal commands, including those understood locally, can leave the computer. A failed interpretation can fall back to a known local command. Execution failures never trigger a second automatic attempt. Stop and explicit one-line dictation remain local outside a pending clarification. The next reply to an AI question goes back to that model.

The model returns actions from a fixed catalogue. A returned plan is checked before Windows receives anything. “Sent” means Windows accepted input without AVC verifying the final state. A green check alone cannot certify that an application completed a task.

## Feature coverage compared with VoxControl

| Area | Available in alpha.4 | Remaining limits |
|---|---|---|
| Speech and interaction | Local Whisper, optional European Portuguese INESC-ID, push-to-talk, wake phrase, text, questions, optional Windows speech | No companion phone client, CLI control session or tray menu. Wake mode requires the phrase again for each reply. |
| Windows | Focus, minimize, maximize, restore, close one named or active window, volume percentage, application launcher, task manager, settings, desktop switching, capture shortcuts | Fixed app list. No general application discovery, brightness, do-not-disturb, lock or power operations. |
| Browser | Address and tab management, search, history, downloads, navigation, zoom, full screen, private window shortcut, bookmark, find | Named tabs rely on accessible titles. Private-window shortcut follows Chromium conventions. No universal cross-browser support. |
| Pointer and accessibility | Numbered accessible buttons, grid refinement and single clicks, cursor movement, exact button labels, scrolling | Primary display for overlays. Buttons must have a unique visible name. No arbitrary coordinate automation or persistent tracking of moving elements. |
| Keyboard and files | One-line Unicode input, named standard folders, Explorer actions, clipboard and editing shortcuts | Hold the voice key with the target focused. No arbitrary paths, batch operations or archive management. |
| Word, Excel, PowerPoint | 27 application-specific shortcuts plus common editing shortcuts | Keyboard layouts and Office language affect results. No full Office object-model automation, pivot tables, parameterized charts or formula editor. |
| Media and messaging | Media transport keys, Spotify, YouTube and WhatsApp Web launch | No contact resolution, message sending workflow, attachments, chat management, repeat or shuffle integration. |
| Community and languages | 104 searchable examples, favourites, aliases, optional interface packs | The new examples use English fallback for French and German. No arbitrary user code or plugin execution. |
| Remote control | No network listener | No mobile pairing, authenticated command API or WebSocket transport. |

## Use safely

- Keep the intended window active when using a shortcut. Keyboard input can have different effects in different applications. Some applications intercept standard shortcuts or reject synthetic input. Do not use dictation in password fields or command consoles.
- “Close Brave” first chooses the original foreground Brave window or a single eligible window. Multiple background candidates are rejected. The confirmed target is checked again by window handle and process ID. AVC posts a normal close request and leaves application save prompts intact.
- “Show numbers” discovers accessible buttons locally. “Click number 3” requests confirmation of the associated label. An inaccessible or ambiguous control fails closed. “Show grid” provides a separate coordinate-based mode. Grid clicks are immediate and cannot be undone. The overlay times out after 30 seconds.
- “Type Olá” previews the text before sending it. Use the shortcut to confirm without moving focus. A different window or title can invalidate the request.
- “Take screenshot” invokes the Windows Print Screen shortcut. Storage and clipping behaviour follow Windows settings. This is separate from sharing a window with an AI provider.
