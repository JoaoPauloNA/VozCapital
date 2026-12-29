# Ditado no campo de origem no macOS

Em Ajustes › Ditado, confira **Inserir ao vivo no campo de origem**. A opção vem ativa em instalações novas e respeita a preferência de inserção já salva. O microfone permite gravar. A Acessibilidade permite atualizar o campo em outro aplicativo. Você decide quais permissões conceder em Ajustes do Sistema › Privacidade e Segurança.

1. Clique no campo de mensagem, por exemplo no Codex ou ChatGPT. Posicione o cursor entre as linhas ou selecione o trecho que deseja substituir.
2. Use o atalho configurado (padrão ⌃ ⇧ R). Se iniciar pelo botão do VozCapital, volte ao campo desejado durante os quatro segundos de contagem.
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

## Testar a inserção na versão 0.3.2

O padrão do Mac é Control Shift R. A primeira abertura migra a combinação antiga Option Espaço para evitar conflito com o Mini. Escolhas diferentes são preservadas quando disponíveis. Se houver conflito, confira o atalho registrado no painel. Ajustes permite selecionar novamente a preferência antiga. Caso nenhum atalho esteja livre, use o botão.

Com inserção ligada, abra a tela de Ditado. Confira a autorização conforme a seção abaixo. Em **Testar sem microfone**, clique em um campo de texto vazio de outro aplicativo durante os quatro segundos. Mantenha o foco no campo. Deve aparecer “Teste” e depois “Teste local.”. Remova o trecho manualmente. O teste dispensa áudio, histórico, área de transferência e envio de mensagens.

Em Ajustes › Ditado, **Compatibilidade Electron** habilita uma segunda forma de escrita para um campo de texto simples inicialmente vazio. Use-a se o editor não permitir escrever a seleção, mas oferecer AXValue gravável. A cada acréscimo o app confere o conteúdo completo que ele próprio inseriu e a posição do cursor. Apenas continuações literais de uma linha são aceitas. Se o reconhecimento mudar uma palavra anterior, a inserção para. Cancelar nesse modo mantém a prévia no editor. Confira o trecho antes de copiar. Um editor com escrita direta continua usando a seleção.

O ensaio isolado WKWebView usa eventos locais do próprio teste e compartilha o controlador de prévia. A escrita AXValue externa depende do suporte do campo e da autorização do macOS. O teste local não garante que o Codex ou ChatGPT exponha essas operações.
## Acessibilidade por aplicativo no macOS 27.3

Na tela Ditado, ative a inserção ao vivo e escolha **Autorizar ChatGPT / Codex**. O pedido identifica exclusivamente com.openai.codex. Confira o nome do destino na caixa do sistema antes de decidir. Volte ao painel e aguarde a atualização do estado. Uma autorização para outro editor não confirma acesso ao Codex. A consulta automática é silenciosa.

Se o sistema não oferecer autorização específica, abra Ajustes do Sistema › Privacidade e Segurança › Acessibilidade e confira o VozCapital e o destino. Se o acesso continuar sem confirmação, use **Copiar**. Para verificar a inserção, clique em **Testar sem microfone** e foque um campo vazio no aplicativo escolhido durante os quatro segundos. Confira a prévia e o resultado final antes de remover o teste.

Ao iniciar e antes de cada escrita, o VozCapital consulta silenciosamente o identificador do aplicativo em foco. No macOS 27.3, cada destino exige acesso próprio. Uma consulta inconclusiva bloqueia a escrita. Em sistemas anteriores sem essa API, vale a autorização tradicional. O botão de autorização é exclusivo do ChatGPT / Codex.
