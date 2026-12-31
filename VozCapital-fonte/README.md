# VozCapital 0.3.6 para macOS

O VozCapital converte fala em texto no Mac com Whisper Base multilíngue. Para experimentar sem usar o microfone, abra **VozCapital.app** com dois cliques, escolha **Importar mídia** e selecione um arquivo com fala. Para MP3, M4A, AIFF, MOV e MP4, o macOS converte o áudio temporariamente em WAV pelo afconvert. A compatibilidade depende do codec. Você também pode arrastar o WAV para a janela. O primeiro resultado aparece em **Início**. O reconhecimento funciona offline com o modelo incluído.

## Ditar em um editor

1. Abra **Ajustes** no VozCapital. Escolha o idioma e confira o atalho. O padrão é **⌃ ⇧ R**. Se outro aplicativo já usar essa combinação, escolha outra. Para mudar o microfone, selecione a entrada padrão em **Ajustes do Sistema → Som → Entrada**.
2. Para voz real, permita o microfone quando solicitado. Clique em **Autorizar ChatGPT / Codex** na janela do VozCapital. Quando o pedido estiver pendente no macOS 27.3, siga **Ajustes do Sistema → Privacidade e Segurança → Ignorar Proteção do Sistema e dos Apps → Adicionar (+) → Solicitações recentes → VozCapital**. Em **Escolher apps**, marque somente ChatGPT / Codex (`com.openai.codex`), com confirmação por uso se preferir. Volte ao mesmo pacote aberto pelo Finder e confira o painel. O botão **Abrir Privacidade e Segurança** aponta para a categoria inicial. Se o sistema não abrir a categoria, siga o caminho manual. Não é preciso conceder controle sobre todos os aplicativos. [Ajuda da Apple](https://support.apple.com/en-us/149699).
3. Coloque o cursor no editor de destino. Pressione o atalho exibido uma vez, fale e pressione novamente para concluir. A janela flutuante mostra o nível do áudio e a duração. Use **Cancelar** para descartar a captura. A partir de 30 segundos o app pede confirmação. Esc funciona com foco na janela de captura.
4. Mantenha o cursor no campo até o fim da transcrição. No macOS, o VozCapital usa a Acessibilidade para verificar a janela, o campo e a seleção antes de substituir a prévia. Mudar para outro campo do mesmo aplicativo interrompe a inserção. Se faltar autorização ou o editor recusar a escrita, confira o trecho já inserido e use **Copiar** e ⌘ V manualmente. Veja o [guia de ditado](LIVE.md).

Para gravar dentro do próprio VozCapital, clique em **Iniciar ditado** e depois em **Parar**. Use o menu **VC** na barra de menus para reabrir a janela, mudar o modo, iniciar ou cancelar um ditado, importar áudio e encerrar. Fechar a janela mantém o aplicativo na barra de menus.

## Ajustar o texto e consultar o histórico

- **Vocabulário** orienta o reconhecimento com nomes e grafias. Em substituições, use uma regra por linha, por exemplo `voz capital => VozCapital`. As substituições distinguem maiúsculas de minúsculas.
- **Modos** também abre com **⌥ ⇧ K**. Original preserva o texto após as substituições. Mensagem retira o ponto final, E-mail inclui saudação e despedida, Nota separa frases em tópicos e Super ajusta espaços e pontuação. Em Personalizado, escreva um modelo como `Resumo da reunião: {texto}`. A formatação usa regras locais.
- **Histórico** permite procurar por texto ou modo. Em **Detalhes**, confira a origem, copie ou salve o texto em TXT, exclua o registro e, se o áudio estiver guardado, ouça, salve em WAV ou reprocesse com os ajustes atuais. O reprocessamento cria uma nova entrada. **Exportar tudo** inclui o histórico completo, mesmo com uma busca ativa.

## Prévia, idioma e contexto

Ative a prévia para acompanhar a hipótese do Whisper durante a gravação. Uma frase parcial pode mudar quando mais áudio chegar. Para reconhecer fala multilíngue, selecione detecção automática ou fixe o idioma da fonte. A tradução do Whisper produz inglês. Na configuração por aplicativo, associe o modo ao aplicativo de origem. Confira o resultado com uma frase curta antes de usar uma regra em um texto longo.

O Qwen2.5-0.5B-Instruct local recebe o texto e a instrução de reescrita. Descreva o tom desejado e o resultado esperado. Por exemplo, “Organize em três tópicos e mantenha todos os números”. Revise a saída antes de usá-la. O modelo pode omitir detalhes ou inventar informações. Em caso de falha, confira o aviso e consulte a transcrição original nos detalhes. O mecanismo limita a entrada a 4.096 tokens, incluindo a instrução, e a resposta a 384 tokens.

## Reuniões

1. Selecione **Reunião**. Use o microfone escolhido e ative **Incluir áudio do sistema nesta sessão** apenas se quiser registrar também a reprodução do Mac. A API ScreenCaptureKit depende da autorização do sistema para captura de tela e áudio. Feche outros aplicativos que possam reproduzir sons privados.
2. Escolha o modelo de notas ou escreva uma instrução. Inicie a sessão, pause quando necessário, retome e pare para processar. Mantenha a janela aberta durante o reconhecimento e o resumo.
3. Abra a reunião salva, confira o texto e edite nomes e notas. As falas são agrupadas por fonte. Várias pessoas na mesma entrada podem aparecer juntas. Procure uma expressão nas reuniões e exporte o texto revisado.

## Dados e privacidade

O app grava ajustes, vocabulário, textos e, por padrão, áudio em `~/Library/Application Support/VozCapital/dados.json`. O arquivo local contém texto legível e amostras de áudio sem criptografia própria. Para usar uma pasta de testes, defina `VOZ_DATA` com o caminho absoluto **da pasta** antes de iniciar o executável. O aplicativo mantém uma trava de escrita enquanto está aberto. Para editar vocabulário pelo terminal, encerre pelo menu da barra de menus.

Em **Ajustes**, desmarque a retenção de áudio ou o salvamento dos próximos ditados. A mudança vale para novos registros. O limite de ditados é manual. Ao excedê-lo, confirme em Ajustes a exclusão dos registros mais antigos. Zero desliga o limite. Use **Histórico** para excluir um item ou **Ajustes** para apagar todo o histórico local. Com o histórico desligado, se o ditado ao vivo protegido do macOS não conseguir entregar o texto ao campo, o VozCapital mantém o resultado na prévia sem alterar a área de transferência. Use **Copiar** para guardar o texto antes de iniciar outro ditado. Outros fluxos de inserção por colagem podem substituir a área de transferência. A área de transferência do macOS, gerenciadores de cópias, backups e exportações podem manter cópias após a exclusão. O reconhecimento ocorre localmente. A CLI imprime o texto no terminal.

## Executar pelo terminal

Consulte [CLI.md](CLI.md) para histórico, reuniões, estatísticas, modos, vocabulário, substituições, exportação e MCP. O servidor local usa stdio e começa sem ferramentas autorizadas.

A partir da pasta `VozCapital-fonte`, ajuste o caminho do WAV de exemplo. Os comandos usam o modelo contido no aplicativo.

```bash
app="../VozCapital.app/Contents/MacOS/VozCapital"
wav="/caminho/para/fala.wav"
"$app" --check
"$app" --transcribe "$wav"
"$app" --import "$wav"
```

`--check` confere a presença dos três arquivos. `--transcribe` executa o reconhecimento em português e escreve o texto na saída padrão. `--import` abre a interface e usa os ajustes do aplicativo. Para testar um binário fora do pacote, aponte `VOZ_MODEL` para a pasta dos arquivos do modelo.

## Compilar e montar o aplicativo

Use um Mac Apple Silicon com macOS 13 ou posterior, ferramentas de linha de comando do Xcode e Rust estável 1.89 ou mais recente com Cargo em `~/.cargo/bin`. O projeto usa Rust 2021, eframe/egui com OpenGL, AppKit e Carbon, cpal para o microfone, hound para WAV, Candle com Accelerate e tokenizers para Whisper. O arquivo `Cargo.lock` fixa as versões. A primeira compilação pode precisar de rede para obter dependências. Para compilar sem rede, prepare o cache do Cargo e o modelo antes de definir `CARGO_NET_OFFLINE=true`.

A reescrita usa Qwen2.5-0.5B-Instruct GGUF. Os arquivos model.gguf e tokenizer.json ficam em Contents/Resources/llm. Confira os hashes em [Modelo.md](../Referencias/Modelo.md). O modelo de fala é **OpenAI Whisper Base multilíngue**, revisão `e37978b90ca9030d5170a5c07aadb050351a65bb`. Use o modelo entregue ou obtenha os três arquivos dessa revisão conforme [Modelo.md](../Referencias/Modelo.md). Mantenha os avisos de licença em `../Referencias`. Execute os comandos a seguir na raiz dos fontes. A primeira etapa copia os pesos do aplicativo entregue para uma pasta separada antes de remontá-lo. Se já tiver um diretório próprio com os três arquivos, defina `VOZ_MODEL` para ele e pule a cópia.

```bash
set -eu
export PATH="$HOME/.cargo/bin:$PATH"
export VOZ_LLM="$(mktemp -d)"
cp ../VozCapital.app/Contents/Resources/llm/{model.gguf,tokenizer.json} "$VOZ_LLM/"
export VOZ_MODEL="$(mktemp -d)"
mkdir -p "$VOZ_MODEL"
cp ../VozCapital.app/Contents/Resources/model/{config.json,model.safetensors,tokenizer.json} "$VOZ_MODEL/"
(
  cd "$VOZ_MODEL"
  shasum -a 256 -c <<'HASHES'
07cadb9f25677c8d50df603e66a98fbd842cce45047139baeb16e6219a1e807b  model.safetensors
a153c53883a6799b6f056b4a8d1a515c9926d03994682ba88a7616618d7da0c1  config.json
27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566  tokenizer.json
HASHES
)
export CARGO_TARGET_DIR="$PWD/target"
cargo test --workspace --release --locked
cargo build --release --locked
bash empacotar.sh
bash tests/icone.sh
codesign --verify --strict --deep ../VozCapital.app
open ../VozCapital.app
```

Feche a versão em uso antes do empacotamento. O script atualiza **../VozCapital.app**, copia o executável, o ícone, os avisos disponíveis e o modelo, aplica assinatura local ad hoc e roda `tests/app.sh`. O pacote resultante é para teste local. A assinatura ad hoc não inclui notarização da Apple. Se o macOS bloquear a abertura, confira a origem e a assinatura antes de decidir se autoriza a versão em **Privacidade e Segurança**.

### Verificações adicionais

Mantenha Exemplo.wav e VozCapital.app ao lado da pasta dos fontes. A amostra sintética em português contém “hoje” e “cidade”. Os testes geram o áudio longo em memória e usam os arquivos de engine/tests/fixtures para os demais formatos. VOZ_MODEL permite indicar outro diretório do modelo. O teste gráfico usa uma pasta temporária própria. Feche o app antes para evitar conflitos de atalho.

```bash
bash tests/regressao7.sh
cargo test --locked -p voz_engine
bash tests/integracao.sh
bash tests/gui.sh
```

## Verificação isolada e limites

Rode `bash tests/isolado.sh` na raiz dos fontes com as dependências em cache. O script usa modelos do pacote, uma base temporária e alvos de compilação próprios. O teste gráfico opcional usa `bash tests/gui.sh` com a amostra sintética. As permissões de microfone, áudio do sistema e colagem exigem validação no Mac de destino.

A captura compacta, os atalhos e o fluxo de pressionar para falar dependem do foco e de outras combinações registradas. Cancelar sinaliza o motor e aguarda um ponto seguro de interrupção. O processamento de um trecho já iniciado pode levar alguns instantes. Para a comparação com a referência, consulte [Cobertura.md](../Referencias/Cobertura.md).

## Variantes de desktop

No Windows e no Linux, extraia todo o pacote e siga o LEIA-ME.md da plataforma. Os executáveis Rust usam primeiro VOZ_MODEL e VOZ_LLM quando definidos. Em seguida verificam as pastas model e llm ao lado do executável e, na falta de cada pasta, a cópia compartilhada em ../VozCapital.app/Contents/Resources. O macOS mantém os modelos em Contents/Resources dentro do aplicativo. No Mac, ⌘ W oculta a janela. Para exibi-la novamente use o menu VozCapital na barra de estado ou o comando show --allow-window da mesma pasta de dados. O menu Janela contém Fechar janela. No Windows e no Linux, fechar a janela encerra o processo. O reconhecimento, a inserção e os atalhos dependem dos dispositivos e das permissões do ambiente. As compilações cruzadas não comprovam execução em cada plataforma.

## Reuniões, vozes e calendário em 0.3.0

Para revisar fala de duas pessoas que usaram o mesmo microfone, abra **Reuniões** e marque **Agrupar vozes por turnos** antes de gravar ou importar um arquivo de reunião. A análise é local e opcional. Ela separa trechos com pausas e compara traços acústicos. Os rótulos são estimativas por entrada de áudio. A Pessoa 1 do sistema não necessariamente corresponde à Pessoa 1 do microfone. Confira as falas contra o áudio. Uma voz pode se dividir em dois grupos, e duas vozes parecidas podem aparecer como uma só. O agrupamento não identifica pessoas.

Nos detalhes da reunião, edite as falas, atribua nomes e una ao turno anterior quando necessário. **Recuperar turnos estimados** substitui as edições da transcrição pelos turnos iniciais. O reconhecimento original por fonte fica separado. As marcações de tempo são aproximadas e não incluem as pausas feitas no gravador. A estimativa executa uma nova transcrição dos trechos. Pode demorar mais e cometer erros diferentes dos do reconhecimento integral.

Em **Reuniões → Importar agenda ICS**, selecione um arquivo local de até 2 MB. A nova importação substitui a lista de eventos futuros. A janela converte horários UTC e fusos IANA para a hora do computador. Datas sem hora aparecem à meia-noite. O leitor não expande séries recorrentes, não acessa contas nem abre links do calendário. Em **Próximos compromissos**, selecione **Vincular** antes de iniciar ou importar uma reunião. O vínculo vale para o próximo registro de reunião. Título e horário ficam com a transcrição. Para receber um aviso na própria janela cinco minutos antes, marque **Lembrar** e mantenha o app aberto. Remover a agenda não apaga reuniões salvas.

## Recortar e anotar

Em **Desenho**, use **Importar imagem** e **Recortar região**. Arraste o retângulo e confirme o recorte ou cancele para manter o original. Para selecionar outra região da tela, escolha **Capturar região…** e confirme **Selecionar região da tela agora**. O seletor do sistema pode pedir permissão. Evite incluir conteúdo particular. A prévia substitui o quadro atual, então exporte antes as alterações que quiser guardar. No Windows, salve a imagem pelo Recorte e importe o PNG. No Linux, a seleção usa gnome-screenshot ou Spectacle quando instalado.

Use + e − para examinar detalhes e Ajustar para retornar. Faça as marcações, dite ou escreva uma legenda e revise a imagem antes de salvar, anexar ou exportar. **Descartar quadro** permite começar em branco sem alterar anexos já guardados. Capturar não envia a imagem a outros aplicativos.

## Atalhos de modos

No Mac use ⌘ ⇧ 1 a 6 para escolher um dos seis modos pela ordem configurada em **Modos**. O app registra combinações globais ao iniciar e sinaliza conflitos. Com a janela em foco também é possível usar Ctrl Shift 1 a 6 no Windows e Linux. Mover um modo na lista muda a posição associada ao número. Confira o modo antes do próximo ditado.

## Transcrever uma amostra no MCP 0.3.1

Na pasta dos fontes, execute `../VozCapital.app/Contents/MacOS/VozCapital mcp --allow-transcribe ../Exemplo.wav`. O servidor decodifica uma única amostra WAV PCM antes de aceitar pedidos. O cliente pode pedir a transcrição desse áudio em português ou com detecção automática. Para trocar de gravação, encerre o processo e inicie outro com a nova amostra. O histórico, o vocabulário e as estatísticas têm autorizações próprias. Consulte o [exemplo JSON-RPC](CLI.md#transcrever-uma-amostra-autorizada).

## Ditado no campo de origem no macOS

Posicione o cursor na mensagem e pressione o atalho exibido, ou inicie pelo botão e volte ao campo em até quatro segundos. Pressione o atalho novamente para concluir. A inserção ao vivo depende de Acessibilidade e suporte do editor. Se o campo recusar a escrita, copie o resultado manualmente. Consulte o [guia de ditado](LIVE.md) para cancelamento, permissões, limitações e teste isolado.

Na atualização para 0.3.2, o macOS migra Option Espaço para Control Shift R. A escolha pode ser revertida em Ajustes. Confira o atalho ativo no painel. Com Acessibilidade autorizada e inserção ligada, use **Testar sem microfone** e clique em um campo vazio em quatro segundos. O [guia de ditado](LIVE.md) descreve a compatibilidade optativa para Electron.
## Acessibilidade por aplicativo no macOS 27.3

Na tela Ditado, ative a inserção ao vivo e escolha **Autorizar ChatGPT / Codex**. O pedido identifica exclusivamente com.openai.codex. Confira o nome do destino na caixa do sistema antes de decidir. Volte ao painel e aguarde a atualização do estado. Uma autorização para outro editor não confirma acesso ao Codex. A consulta automática é silenciosa.

Se o pedido ficar pendente, confira Ajustes do Sistema › Privacidade e Segurança › Ignorar Proteção do Sistema e dos Apps › Adicionar (+) › Solicitações recentes › VozCapital. Em Escolher apps, selecione somente ChatGPT / Codex. Se a escolha específica não estiver disponível, interrompa o teste. Se o acesso continuar sem confirmação, use **Copiar**. Para verificar a inserção, clique em **Testar sem microfone** e foque um campo vazio no aplicativo escolhido durante os quatro segundos. Confira a prévia e o resultado final antes de remover o teste.

Ao iniciar e antes de cada escrita, o VozCapital consulta silenciosamente o identificador do aplicativo em foco. No macOS 27.3, cada destino exige acesso próprio. Uma consulta inconclusiva bloqueia a escrita. Em sistemas anteriores sem essa API, vale a autorização tradicional. O botão de autorização é exclusivo do ChatGPT / Codex.

## Ditado na mensagem do Codex · 0.3.6

1. Use a mesma cópia assinada que recebeu a autorização. No painel confira o estado por aplicativo. Se o macOS não confirmar, clique em Autorizar ChatGPT / Codex e verifique a permissão específica dessa cópia em Ajustes. Depois de atualizar uma assinatura local, o sistema pode pedir nova autorização. A consulta de autorização não testa a escrita.
2. Deixe a caixa de mensagem vazia com o cursor ativo. Use o atalho do painel (Control Shift R por padrão) e mantenha o foco no mesmo editor. A alternativa do botão permite voltar ao campo em quatro segundos. Se o Codex anunciar AXValue gravável em caixa comprovadamente vazia, o VozCapital usa automaticamente essa via em mensagem vazia e confere o trecho, o cursor e o destino antes e depois de cada revisão.
3. Ao trocar de campo ou editar o trecho, confira a prévia. Quando o campo não oferece contagem, seleção ou confirmação da alteração, a inserção é suspensa. O histórico permite recuperar o resultado se estiver habilitado.

### Diagnóstico opcional do próprio aplicativo

O modo `--codex-status` mostra apenas a resposta silenciosa para com.openai.codex. Use a mesma cópia por Launch Services para conferir sua autorização. O executável solto no terminal pode ter outra identidade de autorização. A 0.3.3 não oferece esse comando.

Somente após confirmar acesso, para teste assistido com foco já confirmado na caixa de mensagem vazia do Codex, use `--codex-field` para conferir campo, seleção, tamanho e via de escrita. O modo separado `--codex-live-test` escreve duas prévias e um final do áudio sintético incluído usando o motor local e a sessão de ditado. Ele tenta remover apenas o próprio texto confirmado. Nunca envia a mensagem. Mantenha o cursor parado e revise o campo se houver interrupção. Os diagnósticos não concedem permissões e não informam o texto do editor.

Se o Codex em foco não informar nenhum elemento focado depois da confirmação de acesso, o ditado tenta habilitar temporariamente a árvore de acessibilidade do Electron. O pedido se limita ao processo do Codex e pressupõe que o estado anterior possa ser consultado. Uma árvore já ativa é preservada. A sessão tenta restaurar o estado anterior ao terminar. Acesso não confirmado, versão incompatível ou foco inseguro interrompem a inserção. O recurso depende do comportamento da versão do editor e da autorização concedida a esta instalação no Mac.

### Interpretar a inserção ao vivo na versão 0.3.6

Com o cursor na caixa de mensagem, acione o atalho do painel. “Aguardando prévia” indica que o campo foi validado e que ainda falta confirmar o texto. “Prévia confirmada no campo” aparece após a alteração e a conferência do trecho. Se o foco mudar, pare e confira a edição. Se o painel mostrar apenas a prévia local, confira a solicitação recente da mesma cópia. O status do Terminal não comprova a permissão da janela. A assinatura local muda com o executável e uma cópia nova pode exigir nova confirmação.

Na 0.3.6 o painel distingue a escrita pendente da confirmação pelo editor. Mantenha o cursor no destino até o fim. Se a confirmação falhar, confira o campo antes de copiar a transcrição. Consulte [LIVE.md](LIVE.md) para interpretar os diagnósticos de foco, seleção e contagem.

No Codex, o modo padrão prioriza AXValue quando o campo está comprovadamente vazio e permite essa operação. Em Ajustes › Ditado, a opção **digitação Unicode do resultado final nesta sessão** começa desligada. Digite apenas com o cursor parado. O macOS entrega ao campo ativo do aplicativo. Evite trocar de foco durante o envio. Essa opção mantém as prévias no painel e só digita o resultado final de uma linha. Se a entrega ficar incerta, confira o campo antes de copiar. Sem histórico, o resultado de uma entrega suspensa fica somente em memória na página Ditado até outra sessão ou o encerramento. Leia [LIVE.md](LIVE.md) antes de usar.
