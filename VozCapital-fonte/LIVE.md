# Ditado no campo de origem no macOS

Em Ajustes › Ditado, confira **Inserir ao vivo no campo de origem**. A opção vem ativa em instalações novas e respeita a preferência de inserção já salva. O microfone permite gravar. A Acessibilidade permite atualizar o campo em outro aplicativo. Você decide quais permissões conceder em Ajustes do Sistema › Privacidade e Segurança.

1. Clique no campo de mensagem, por exemplo no Codex ou ChatGPT. Posicione o cursor entre as linhas ou selecione o trecho que deseja substituir.
2. Use o atalho configurado (padrão ⌥ Espaço). Se iniciar pelo botão do VozCapital, volte ao campo desejado durante os quatro segundos de contagem.
3. Aguarde a gravação e fale. Mantenha o foco e a seleção até a conclusão. O Whisper local revisa o texto provisório no mesmo intervalo. Use o atalho novamente para finalizar. O VozCapital não envia a mensagem.
4. Para desistir, use Cancelar. A restauração da seleção original depende de ainda ser possível confirmar o campo e o trecho inserido. Se ocorrer perda de foco ou alteração, confira a última prévia manualmente antes de colar o resultado.

O aplicativo verifica a janela, o campo, o cursor, o tamanho do documento e o texto próximo da inserção. Uma divergência interrompe as escritas da sessão. O intervalo original aceita até 4.096 unidades UTF-16. Campos de senha identificados e editores sem acesso de leitura e substituição do intervalo impedem a inserção. As prévias dispensam a área de transferência. Se o painel avisar de incompatibilidade ou permissão pendente, use **Copiar** no resultado e cole no destino desejado.

O reconhecimento parcial reprocessa áudio acumulado. O intervalo de consulta de 1,1 segundo soma-se ao custo de inferência, que varia com o equipamento e a duração da fala. Uma gravação curta pode terminar antes da primeira revisão. Windows e Linux continuam com inserção final.

## Verificação isolada

Com a versão macOS compilada e o modelo local, execute a partir da pasta da fonte, ajustando o caminho do executável se necessário.

```sh
VOZ_MODEL="$PWD/../VozCapital.app/Contents/Resources/model" ../VozCapital.app/Contents/MacOS/VozCapital --self-test-field ../Exemplo.wav
```

O teste usa Whisper real com áudio sintético e um NSTextView próprio sem janela. Exercita revisão, conclusão, seleção Unicode, múltiplas linhas, cancelamento, edição e mudança de cursor. Simula a perda de foco. O adaptador externo de Acessibilidade e os editores de Codex, ChatGPT e Electron permanecem sem validação em sessão real. Um editor web pode expor o texto de maneira incompatível ou recusar a substituição.
