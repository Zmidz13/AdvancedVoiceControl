# AdvancedVoiceControl

Controla o Windows por voz ou por texto. Os comandos habituais funcionam localmente. A interpretação por IA é opcional e vem desativada.

[Transferir para Windows x64](https://github.com/Zmidz13/AdvancedVoiceControl/releases/tag/v0.1.0-alpha.4) · [English](README.md)

![Vista geral no modo escuro](docs/images/dark.png)

## Instalar e falar

1. Em Windows 10 ou 11 x64, executa o **Setup** ou extrai o ZIP **Portable** e abre AdvancedVoiceControl.exe. A versão alfa ainda não tem assinatura digital. Confere o SHA-256 em SHA256SUMS.txt. Instala o [runtime Microsoft C++ x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) se necessário.
2. Em **Definições**, escolhe o microfone e testa o nível durante cinco segundos.
3. Escolhe um modelo Whisper e clica em **Transferir**. O Tiny é mais leve. O Small ocupa mais memória. Podes interromper e retomar a transferência. Guarda a escolha e reinicia a aplicação.
4. Mantém **Ctrl direito** premido, diz «aumenta o volume» e larga. Também podes escrever um pedido sem instalar um modelo.
5. Para interromper, prime **F12** ou diz «para». A voz precisa de tempo para ser transcrita. Em caso de urgência, usa a tecla.

Para mudar de versão, fecha a aplicação e volta a executar o instalador ou substitui os ficheiros portáteis. Ambas as versões utilizam %LOCALAPPDATA%\AdvancedVoiceControl. A desinstalação preserva os modelos, as definições e as credenciais. Para os apagar, remove primeiro as chaves nas definições e elimina a pasta de dados se já não precisares dela.

## Controlar janelas

- Mantém Ctrl direito premido na janela pretendida, diz «minimizar janela» e larga. Experimenta «restaurar Brave», «maximizar Brave» ou «foca o Brave».
- Para «fechar Brave», confirma com o atalho e «sim». Se houver várias janelas, põe a pretendida em primeiro plano antes do pedido. F12 cancela.
- Diz «mostra os números» e «clica no número três» para escolher um botão identificado. Revê o nome antes de confirmar. Para maior precisão na grelha, diz «amplia o número três» antes de escolher uma célula.
- Pesquisa os 104 exemplos em **Comandos**. Em **Atividade**, verifica se o pedido foi interpretado localmente ou pela IA. Em **Definições → IA**, podes dar prioridade ao modelo mesmo para comandos locais. Isto pode aumentar o custo da API.

## Experimentar

- «Vai ao ChatGPT» procura um separador acessível no navegador em primeiro plano. «Abre um novo separador com o ChatGPT» envia o endereço ao navegador predefinido do Windows.
- «Fecha o separador do X» requer confirmação. Responde «sim» ou «não» sem mudar de janela. A identificação baseia-se no título acessível e não autentica o domínio.
- «Mostra a grelha» e «clica no número 3» selecionam a célula superior direita do ecrã principal. A grelha expira após 30 segundos. Usa apenas alvos seguros.
- Em **Definições**, escolhe o fornecedor, indica o modelo, guarda a chave e testa a ligação. O teste pode ter custos. As chaves ficam no Gestor de Credenciais do Windows. Introduz novamente as chaves de versões anteriores. A IA pode receber texto, o nome da aplicação ativa e esclarecimentos. O áudio permanece local.

## Personalizar

- Em **Voz e atalhos**, altera a tecla ou ativa a escuta local contínua. Diz a frase e o comando de seguida, por exemplo «Olá Atlas, aumenta o volume». F12 suspende a escuta. Para português europeu, consulta a [instalação opcional do INESC-ID](docs/speech-models.md).
- Em **Comandos**, guarda favoritos e frases alternativas. Em **Preferências**, escolhe o canto e a duração do indicador. «Enviado» significa que o Windows recebeu o pedido sem confirmação do resultado. Responde a perguntas com o atalho ou por escrito.
- Em **IA**, pesquisa os modelos do serviço. Para dar contexto visual, ativa a interpretação e os pedidos de imagem e guarda. Confirma a janela e o destino antes de cada envio. A análise da imagem só pode responder ou pedir esclarecimentos. Pode haver custos por pedido.
- Em **Idiomas**, escolhe português, inglês ou espanhol ou transfere francês e alemão. Algumas mensagens continuam em português.

O histórico dura uma sessão. O ditado de uma linha exige confirmação. Não há scripts do utilizador ou atualização automática. Confirma apenas em alvos seguros. Enter e Delete podem enviar ou apagar conteúdo na aplicação ativa. Algumas ações apenas confirmam o envio do comando.

[Definições](docs/images/settings.png) · [Testes e limites](docs/qa.md) · [Arquitetura](docs/architecture.md) · [Segurança](SECURITY.md) · [Contribuir](CONTRIBUTING.md) · [Roteiro](ROADMAP.md)

Licença à escolha entre [MIT](LICENSE-MIT) e [Apache-2.0](LICENSE-APACHE).
