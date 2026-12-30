# Ditado no campo de mensagem do Codex · VozCapital 0.3.5

## Autorizar a cópia certa

1. Abra o VozCapital.app 0.3.5 que pretende usar. Na tela Ditado, confira **Inserir ao vivo no campo de origem** e o atalho exibido. No Mac o padrão é **Control Shift R**. Se outra combinação estiver registrada, use a que o painel mostra.
2. Clique em **Autorizar ChatGPT / Codex** na janela do VozCapital. Quando o pedido estiver pendente no macOS 27.3, siga **Ajustes do Sistema → Privacidade e Segurança → Ignorar Proteção do Sistema e dos Apps → Adicionar (+) → Solicitações recentes → VozCapital**. Em **Escolher apps**, marque somente ChatGPT / Codex (`com.openai.codex`), com confirmação por uso se preferir. Volte ao mesmo pacote aberto pelo Finder e confira o painel. O botão **Abrir Privacidade e Segurança** aponta para a categoria inicial. Se o sistema não abrir a categoria, siga o caminho manual. Não é preciso conceder controle sobre todos os aplicativos. [Ajuda da Apple](https://support.apple.com/en-us/149699).
3. Se aparecer pendência, confira se autorizou a mesma instalação. No macOS 27.3 ou posterior, a ausência da chave de autorização específica bloqueia a tentativa. Em versões anteriores sem essa chave, o app só consulta o estado legado preexistente. Os diagnósticos abaixo não abrem pedidos de autorização.

## Usar o ditado

Clique na caixa de mensagem vazia do Codex e use o atalho. Pelo botão do VozCapital, volte à caixa antes de terminar a contagem de quatro segundos. Para ditar com a própria voz, é necessária a permissão de microfone. Durante o teste sintético abaixo não há captura de voz.

Mantenha a mesma janela, campo e cursor. A prévia local do Whisper pode revisar palavras enquanto você fala. A frequência depende do tempo de processamento do Mac. Ao parar pelo atalho, confira o resultado antes de enviar. Se quiser interromper, use Cancelar. Mudanças no campo podem impedir a remoção segura da prévia. Confira o texto antes de tentar novamente.

Em caixa vazia do Codex, caso falte escrita direta por seleção, o app pode usar AXValue quando o destino declarar essa propriedade gravável e permitir verificar o resultado. Esse caminho é automático e restrito ao trecho iniciado em campo vazio. Se faltar o elemento focado e houver acesso ao Codex, o app tenta ativar temporariamente a árvore de acessibilidade do Electron apenas quando conseguir confirmar que estava desligada. Ao fim, tenta restaurar esse estado. Um campo protegido, outra janela, um cursor movido ou a impossibilidade de verificar o trecho interrompem o fluxo. Para recuperar o texto, consulte a prévia ou o histórico se estiver habilitado.

## Teste assistido no próprio pacote

Na pasta que contém VozCapital.app, defina a função abaixo no Terminal do Mac. Ela inicia o pacote em segundo plano por Launch Services e registra apenas o estado de cada etapa em arquivos temporários. Mantenha a mesma cópia do aplicativo durante todo o ensaio.

```bash
app="$PWD/VozCapital.app"
diag="$(mktemp -d)"
prova() {
  open -n -g -j -W --stdout "$diag/$1.out" --stderr "$diag/$1.err" "$app" --args "$1"
  cat "$diag/$1.out" "$diag/$1.err"
}
prova --codex-status
```

- `codex_permission=denied` indica que o macOS não confirmou acesso ao destino para este processo. Pare aqui e confira a autorização acima.
- `unavailable` indica que a consulta não pôde ser feita. Confira a versão do sistema e a instalação.
- `allowed` permite conferir o campo. A escrita ainda depende do foco e do suporte do editor.

Somente após obter `allowed`, digite `sleep 5; prova --codex-field` no Terminal. Durante os cinco segundos, clique na **caixa de mensagem vazia** do Codex, sem seleção ou rascunho. Esse modo só confere o destino. Espere `focus=confirmed empty=true` e a via de edição. Se o alvo estiver errado ou o foco mudar, repita a preparação. Se o foco AX não aparecer, clique novamente na caixa de mensagem. Se a seleção, a contagem ou a escrita não forem suportadas, use a prévia local.

**A etapa seguinte escreve texto de teste.** Só execute se quiser testar a inserção agora, no mesmo campo vazio. Digite `sleep 5; prova --codex-live-test` no Terminal e retorne ao campo vazio durante a contagem. Não mexa na seleção até terminar. O aplicativo reconhece três trechos cumulativos do Exemplo.wav incluído e usa a mesma sessão de prévia e revisão do ditado. Procure duas linhas `partial=confirmed`, uma `final=confirmed` e `cleanup=confirmed`. O teste não envia a mensagem, não usa a área de transferência e só tenta remover o trecho que ainda corresponder integralmente ao próprio exemplo. Se parar antes da limpeza, confira o campo manualmente. Não repita em cima de texto existente.

## Ensaio isolado para desenvolvimento

Na raiz dos fontes, com a amostra e o pacote na pasta superior e dependências em cache, execute:

```bash
VOZ_MODEL="$PWD/../VozCapital.app/Contents/Resources/model" ../VozCapital.app/Contents/MacOS/VozCapital --self-test-field ../Exemplo.wav
cargo test --offline --release --locked --test web
```

O primeiro teste usa um NSTextView próprio. O segundo usa WKWebView contenteditable local, que pode recorrer a eventos locais exclusivos do ensaio. Esses testes não comprovam permissão nem inserção no Codex. A verificação no destino exige o teste assistido com foco confirmado.

### Quando o Terminal indica acesso e a janela mostra pendência

O macOS avalia a requisição de Acessibilidade conforme o processo e a atribuição de responsabilidade da sessão de lançamento. A execução do binário interno por um terminal autorizado pode refletir a autorização do processo responsável por essa execução. Ao abrir o pacote pelo Finder ou pelo comando open, o sistema pode atribuir o pedido ao próprio VozCapital. Assim, mesmo com executável idêntico, os resultados podem divergir. O estado isolado por si só não revela qual concessão foi usada.

Para ditar pela janela ou pelo atalho, confira o **painel da instalação aberta pelo Finder**. Use a consulta por Launch Services descrita acima, na mesma cópia. Se o executável solto mostrar `allowed` e o pacote retornar `denied`, interrompa o teste. Feche cópias antigas antes de conferir manualmente a instalação e o destino ChatGPT / Codex nos Ajustes do macOS. A troca de assinatura local pode exigir nova autorização para a cópia atual. Confira novamente no painel e prossiga somente após confirmar o acesso específico. Nunca use o executável solto como atalho para inserir texto ou como prova da autorização do aplicativo aberto pelo Finder.

A preferência de compatibilidade para outros editores também vale para o botão **Testar sem microfone**. Use uma caixa comum vazia. Com a preferência desligada, o teste recusa editores que dependem de AXValue. A exceção automática continua limitada ao Codex em campo compatível vazio.

### Interpretar a inserção ao vivo na versão 0.3.5

Com o cursor na caixa de mensagem, acione o atalho do painel. “Aguardando prévia” indica que o campo foi validado e que ainda falta confirmar o texto. “Prévia confirmada no campo” aparece após a alteração e a conferência do trecho. Se o foco mudar, pare e confira a edição. Se o painel mostrar apenas a prévia local, confira a solicitação recente da mesma cópia. O status do Terminal não comprova a permissão da janela. A assinatura local muda com o executável e uma cópia nova pode exigir nova confirmação.
