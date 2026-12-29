# VozCapital no Linux x86_64

## Iniciar

Use uma sessão gráfica Linux de 64 bits x86_64 com glibc 2.31 ou posterior. A compilação cruzada usa Zig com alvo GNU 2.31. Instale as bibliotecas de execução do seu ambiente para ALSA, xkbcommon, X11 e OpenGL. No Debian 12, confira libasound2, libxkbcommon0, libx11-6, libgl1, libxi6, libxcursor1 e libxrandr2. O seletor de arquivos usa o portal do desktop.

A busca usa primeiro VOZ_MODEL e VOZ_LLM com caminhos absolutos. Em seguida procure manter as subpastas model e llm junto ao executável Linux. Como última alternativa mantenha VozCapital.app ao lado da pasta Linux para compartilhar os modelos de Contents/Resources/model e Contents/Resources/llm. Mantenha Exemplo.wav ao lado da pasta Linux para executar os testes abaixo.

No terminal, a partir desta pasta Linux, execute:

```bash
chmod +x ./VozCapital
./VozCapital doctor
./VozCapital --check
./VozCapital --transcribe ../Exemplo.wav
./VozCapital
```

O comando doctor deve indicar whisper e qwen como true. Para um teste com histórico isolado, defina `export VOZ_DATA="$(mktemp -d)"` antes de abrir a janela. A pasta usual é XDG_DATA_HOME/VozCapital ou ~/.local/share/VozCapital. Dados de texto e áudio ficam em disco conforme as opções da janela. Encerre pelo comando de saída para liberar a trava de escrita. Consulte [CLI e MCP](../VozCapital-fonte/CLI.md) usando `voz="$PWD/VozCapital"` como executável.

## Integração com o desktop

- Escolha uma entrada ALSA no painel de áudio. Para áudio de reunião, habilite a fonte de sistema para abrir o monitor padrão do PulseAudio ou PipeWire com compatibilidade PulseAudio. A biblioteca libpulse.so.0 (libpulse0 no Debian) e o socket local em XDG_RUNTIME_DIR/pulse/native são necessários. Se o servidor não oferecer esse monitor, a captura do sistema retorna erro. Você pode ditar pelo microfone ou importar uma gravação local.
- Em X11, tente o atalho global configurado. Se o ambiente reservar Alt + Espaço, selecione outra combinação. A colagem verifica o processo de destino e a restauração é limitada a texto. Para conteúdo rico, use o histórico. No Wayland, prefira o botão de gravar e a cópia manual. O compositor pode recusar atalhos globais e simulação de teclas.
- Use a janela principal para controlar o ditado. Para reabrir a janela de uma instância existente, use `./VozCapital show --allow-window`. Para enviar um desenho, exporte o PNG e arraste o arquivo pelo gerenciador de arquivos. O menu de bandeja e o arraste direto do desenho dependem da plataforma.
- Importe WAV, MP3, AIFF, M4A ou MP4 com faixa de áudio compatível. O motor usa Symphonia local. Conteúdo protegido ou com codec incompatível pode falhar.

A compilação foi feita num Mac Apple Silicon. A validação de hardware, atalhos, foco, área de transferência e áudio do sistema requer uma sessão Linux de destino.

## Reuniões e desenho na versão 0.3.1

Em Reuniões, importe uma agenda ICS local, selecione Vincular e escolha o arquivo de reunião. Lembretes são optativos e dependem do app aberto. Agrupar vozes é uma estimativa local por fonte. Revise os turnos junto ao texto original. Nos Modos use Ctrl Shift 1–6 com a janela ativa. No Desenho, importe uma imagem sintética, escolha Recortar região e revise a prévia antes de anexar. Para transferir ao editor, exporte o PNG. Consulte README.md dos fontes para as limitações de plataforma.

O ditado é inserido ao finalizar nesta plataforma. A atualização do campo durante a fala está em teste no macOS. A opção `mcp --allow-transcribe ARQUIVO` permite ao cliente transcrever apenas a amostra WAV local escolhida pelo operador. Consulte o guia da CLI.
