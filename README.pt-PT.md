# AdvancedVoiceControl

**A tua voz. O teu computador. As tuas regras.**

O AdvancedVoiceControl (AVC) é um agente de controlo por voz e automação do ambiente de trabalho, nativo em Rust e orientado para Windows. Foi concebido para executar comandos simples localmente, usar reconhecimento de voz offline e recorrer a um modelo de IA apenas quando a interpretação o justifica.

> **Estado:** desenvolvimento inicial. A primeira versão pública está focada no Windows, push-to-talk, reconhecimento local, comandos determinísticos e interpretação opcional por IA. Consulta o [roteiro](ROADMAP.md) para distinguir o que está implementado do que ainda está planeado.

## Princípios

- **Local primeiro:** os comandos conhecidos são resolvidos no computador, sem chamadas à API.
- **Push-to-talk:** Ctrl direito é a tecla predefinida. O microfone só é aberto enquanto a tecla está premida.
- **Privacidade:** a transcrição Whisper é local; telemetria, envio de falhas e retenção de áudio estão desligados por predefinição.
- **Segurança:** a IA propõe ações tipadas e limitadas. Não recebe acesso a uma shell arbitrária.
- **Interrupção imediata:** «para» cancela a tarefa em curso; ações contínuas verificam o estado de cancelamento.
- **Extensibilidade:** arquitetura modular em Rust, com fornecedores de IA opcionais e integrações nativas.

## Requisitos

- Windows 10/11 de 64 bits.
- Rust stable, Visual Studio Build Tools com a carga de trabalho C++ e Windows SDK.
- CMake e LLVM/Clang com libclang. A configura??o local predefinida espera encontrar o libclang em `C:\Program Files\LLVM\bin`; define `LIBCLANG_PATH` se o instalares noutro local.
- Microfone. GPU dedicada é opcional.

## Instalação para desenvolvimento

~~~powershell
git clone https://github.com/Zmidz13/AdvancedVoiceControl.git
cd AdvancedVoiceControl
cargo build --release
cargo run -p avc-desktop
~~~

Na primeira execução, a aplicação cria a configuração e as pastas de dados do utilizador. É necessário obter um modelo Whisper compatível em formato GGML; o modelo predefinido é ggml-small.bin.

## Fornecedor de IA opcional

Copia .env.example para .env e configura a tua própria chave:

~~~dotenv
AVC_API_KEY=a-tua-chave
AVC_API_BASE_URL=https://api.deepseek.com
AVC_MODEL=deepseek-chat
~~~

Não publiques o ficheiro .env. O AVC funciona sem uma chave de API. A interpretação por IA só é ativada quando configurada explicitamente. O modelo recebe a transcrição e um esquema restrito de ações, nunca o áudio bruto.

## Controlos de voz

| Entrada | Comportamento |
|---|---|
| Manter **Ctrl direito** premido | Abrir o microfone e captar a fala |
| Largar **Ctrl direito** | Fechar o microfone e transcrever |
| Dizer **«para»** | Pedir o cancelamento da tarefa atual |
| Escrever um comando | Usar o mesmo motor sem gravação de áudio |

Ctrl esquerdo não ativa o push-to-talk.

## Definições da aplicação

A página **Definições** permite escolher o microfone, o idioma de reconhecimento, o número de threads, o fornecedor/modelo de IA, o navegador predefinido, o limite de ações e o arranque minimizado. A lista de microfones pode ser atualizada sem reiniciar.

As alterações são guardadas em `%LOCALAPPDATA%\AdvancedVoiceControl\config\settings.toml`. Como o motor de áudio e o fornecedor são inicializados no arranque, fecha e volta a abrir a aplicação depois de guardar.

A chave API permanece no ficheiro `.env` e nunca é apresentada na interface. As variáveis `AVC_MODEL` e `AVC_API_BASE_URL`, quando definidas no ambiente, têm prioridade sobre os campos correspondentes das definições.

## Segurança

A saída do modelo é tratada como entrada não fidedigna. O modelo não pode executar comandos arbitrários, PowerShell ou aceder diretamente ao sistema de ficheiros. Cada ação passa por validação, limites de execução e política de confirmação. Ações não suportadas ou ambíguas falham de forma explícita.

Consulta o [modelo de segurança](docs/security-model.md), a [arquitetura](docs/architecture.md) e o [roteiro](ROADMAP.md).

## Desenvolvimento

~~~powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
~~~

## Licença

Apache-2.0. Contribuições são bem-vindas. Lê o [guia de contribuição](CONTRIBUTING.md), o [código de conduta](CODE_OF_CONDUCT.md) e a [política de segurança](SECURITY.md).
