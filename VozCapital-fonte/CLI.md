# Terminal e integrações locais

Abra o Terminal na pasta que contém VozCapital.app e execute em Bash ou Zsh.

```bash
voz="$PWD/VozCapital.app/Contents/MacOS/VozCapital"
"$voz" --help
"$voz" doctor
"$voz" --check
"$voz" --transcribe Exemplo.wav
"$voz" transcribe Exemplo.wav auto
"$voz" transcribe Exemplo.wav translate:pt
```

A transcrição local escreve texto na saída padrão. O idioma padrão é português. Use auto para detectar ou translate:auto para obter inglês. VOZ_MODEL indica o diretório do Whisper e VOZ_LLM indica o diretório do Qwen. Os comandos de histórico usam VOZ_DATA ou a pasta Library/Application Support/VozCapital da conta atual. Para experimentar em uma base vazia, execute `export VOZ_DATA="$(mktemp -d)"` antes das consultas.

## Consultas e edições

Cada invocação abaixo requer consentimento local explícito. Encerre o aplicativo pelo menu antes de editar vocabulário ou substituições. A trava de escrita recusa edições concorrentes antes de carregar a base. A interface mantém dados em memória e uma gravação simultânea pode sobrescrever a alteração. As edições atualizam o arquivo dados.json completo. Use um termo por linha. O separador reservado das substituições é =>.

```bash
"$voz" history --limit 10 --mode Nota --since 2026-01-01 --before 2027-01-01 --allow-private
"$voz" search "cidade" --allow-private
"$voz" read --raw --allow-private
"$voz" meetings --allow-private
"$voz" meetings search "cidade" --allow-private
"$voz" meetings read --transcript --allow-private
"$voz" stats --allow-private
"$voz" modes --allow-private
"$voz" vocab add Lisboa --allow-private
"$voz" vocab --allow-private
"$voz" vocab remove Lisboa --allow-private
"$voz" snippets set sig "Com os melhores cumprimentos" --allow-private
"$voz" snippets --allow-private
"$voz" snippets remove sig --allow-private
"$voz" export -f jsonl --allow-private
"$voz" export -f markdown --allow-private
```

As consultas retornam JSON. A busca usa trecho literal sem distinção de maiúsculas. Listas mostram os 20 itens recentes por padrão, com limite de 1 a 100. A data inicial é inclusiva e a final é exclusiva. Use read ou meetings read com o identificador decimal entre aspas para selecionar um registro. A leitura sem identificador retorna o mais recente. A exportação inclui os textos finais em ordem cronológica, com filtros opcionais de modo e datas. Para trazer a janela da instância aberta à frente, execute `"$voz" show --allow-window` com a mesma pasta VOZ_DATA. O comando cria somente um marcador de exibição. Os comandos de gravação, seleção de modo e ajustes ficam na janela do aplicativo.

## MCP por entrada e saída padrão

Informe ao cliente o caminho absoluto do executável acima como comando e uma lista de argumentos iniciada por mcp. Execute apenas com clientes em que confia. O cliente pode encaminhar as respostas a terceiros. Para testar o protocolo localmente, use um diretório sintético.

```bash
VOZ_DATA="$(mktemp -d)" "$voz" mcp --allow-stats <<'RPC'
{"jsonrpc":"2.0","method":"initialize","id":1,"params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"teste","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","method":"tools/list","id":2}
{"jsonrpc":"2.0","method":"tools/call","id":3,"params":{"name":"stats","arguments":{}}}
RPC
```

O processo encerra ao fechar a entrada. Cada linha contém uma mensagem JSON-RPC 2.0 com até 1 MiB. Por padrão a lista de ferramentas está vazia. Combine somente as permissões necessárias para a sessão.

| Argumento | Ferramentas de leitura |
| --- | --- |
| --allow-transcribe ARQUIVO | transcribe |
| --allow-stats | stats, modes |
| --allow-vocab | vocab, snippets |
| --allow-history | history, search, read, meetings, search_meetings, read_meeting |

A última permissão inclui texto original, notas, resumo e transcrição por meio das consultas individuais. Use tools/list para obter o esquema de argumentos. Os identificadores são strings. A busca exige query. A resposta textual contém JSON. Para revogar, encerre o processo e retire o argumento no cliente. A integração usa somente stdio, sem servidor HTTP, instalação automática, captura de áudio ou acesso à área de transferência.

## Exibir a janela

Com a interface já aberta, execute `"$voz" show --allow-window` usando a mesma pasta VOZ_DATA. O processo solicita a exibição por um marcador local e a janela consome o pedido no próximo ciclo da interface. O comando só confirma o envio. A gravação e as autorizações do macOS continuam sob controle do usuário. Enquanto o aplicativo detiver a trava .writer.lock, consultas leem a última versão salva. Encerre pelo menu para liberar a escrita. O sistema libera a trava ao encerrar o processo, mesmo que o arquivo permaneça no disco.

## Transcrever uma amostra autorizada

Execute na pasta que contém o aplicativo e Exemplo.wav. O operador escolhe o arquivo antes da sessão. O Whisper Base processa o áudio localmente. O cliente recebe o texto e pode compartilhá-lo conforme as próprias configurações. Use um cliente de confiança.

```bash
voz="$PWD/VozCapital.app/Contents/MacOS/VozCapital"
"$voz" mcp --allow-transcribe "$PWD/Exemplo.wav" <<'RPC'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"teste","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"transcribe","arguments":{"language":"pt"}}}
RPC
```

O resultado fica em `result.content[0].text`. O único argumento opcional é `language`, com `pt` como padrão e `auto` para detectar o idioma. Caminhos vindos do cliente são recusados. Sem a opção inicial, a ferramenta fica ausente. O processo lê uma vez um arquivo regular local WAV PCM inteiro, mono ou estéreo, 8 a 96 kHz, 8, 16, 24 ou 32 bits, entre 0,1 e 60 segundos e até 16 MiB. O áudio fica na memória até o encerramento. Alterar o arquivo depois do início da sessão não muda a amostra. A transcrição não usa microfone, rede ou histórico. Feche a entrada para encerrar e reinicie com outro arquivo para mudar a autorização.
