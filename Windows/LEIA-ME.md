# VozCapital 0.3.1 para Windows x64

Extraia o pacote inteiro em uma pasta gravável. Abra **VozCapital.exe**. Guarde as pastas **model** e **llm** junto do executável. O reconhecimento usa Whisper Base e a reescrita usa Qwen2.5 local. O pacote é uma compilação cruzada de teste para Windows x64, sem assinatura de distribuidor. Não há confirmação de funcionamento em hardware Windows nesta rodada. O alvo ARM64 passou pela verificação de tipos, sem binário ARM64 nesta pasta.

Para verificar os modelos sem abrir o microfone, use o PowerShell na pasta extraída.

```powershell
.\VozCapital.exe doctor
.\VozCapital.exe transcribe .\Exemplo.wav pt
```

Se o exemplo estiver fora da pasta, ajuste o caminho do WAV. O diagnóstico deve mostrar whisper e qwen como true. Para cada modelo, o programa usa primeiro o diretório indicado em VOZ_MODEL ou VOZ_LLM, depois a subpasta vizinha model ou llm. Na distribuição compartilhada, também verifica a pasta VozCapital.app ao lado da pasta Windows, em Contents/Resources. Caminhos definidos manualmente têm prioridade inclusive se estiverem incorretos.

Em **Ajustes → Ditado e áudio**, escolha o dispositivo e confira o atalho global. Confira o acesso ao microfone nas configurações de privacidade do Windows. Se o editor estiver em outro nível de permissão ou recusar a inserção, abra o histórico e use **Copiar** e Ctrl V. Use **Exportar PNG** para enviar desenhos a outros aplicativos. A captura de áudio de saída em reuniões depende de uma entrada de monitor compatível. A versão Windows não dispõe do menu de status do macOS. Fechar a janela encerra o programa.

O histórico fica na pasta VozCapital dentro de LOCALAPPDATA ou, na ausência dela, APPDATA. Use VOZ_DATA para uma pasta de teste separada. Não compartilhe o histórico com uma instância em execução. O arquivo de dados pode guardar texto e gravações sem criptografia própria. Para rever sua escolha, abra **Ajustes → Privacidade**.

## Reuniões e desenho na versão 0.3.1

Em Reuniões, importe uma agenda ICS local, selecione Vincular e escolha o arquivo de reunião. Lembretes são optativos e dependem do app aberto. Agrupar vozes é uma estimativa local por fonte. Revise os turnos junto ao texto original. Nos Modos use Ctrl Shift 1–6 com a janela ativa. No Desenho, importe uma imagem sintética, escolha Recortar região e revise a prévia antes de anexar. Para transferir ao editor, exporte o PNG. Consulte README.md dos fontes para as limitações de plataforma.

O ditado é inserido ao finalizar nesta plataforma. A atualização do campo durante a fala está em teste no macOS. A opção `mcp --allow-transcribe ARQUIVO` permite ao cliente transcrever apenas a amostra WAV local escolhida pelo operador. Consulte o guia da CLI.
