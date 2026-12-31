# VozCapital

Ditado, transcrição de arquivos e notas de reunião com processamento local. A interface usa Rust, egui e eframe. O motor executa o Whisper Base multilíngue e o Qwen2.5-0.5B-Instruct com Candle.

No modo **Original**, o Whisper converte fala em texto. A reescrita opcional usa o Qwen. Depois de obter os modelos, o reconhecimento funciona offline, sem chave de API ou cobrança por minuto.

![Reunião com falas sintéticas de duas fontes](Referencias/Interface.png)

## Ditado ao vivo no Mac · 0.3.6

O atalho padrão **Control + Shift + R** deixa Option + Espaço livre para o Mini. O aplicativo indica o atalho ativo e permite escolher outra combinação em Ajustes. Para iniciar pelo botão, clique em **Iniciar ditado** e volte à caixa de texto em quatro segundos.

A versão 0.3.6 distingue a prévia local do texto confirmado no campo. Se a autorização da sua instalação estiver em andamento, mantenha essa cópia até concluir o teste. Trocar um executável com assinatura local pode exigir nova autorização.

No macOS 27.3, peça acesso apenas ao aplicativo de destino. Se não houver novo aviso, confira **Privacidade e Segurança → Ignorar Proteção do Sistema e dos Apps → + → Solicitações recentes → VozCapital** e escolha somente o destino. Para conferir a configuração, use **Testar sem microfone** e clique em um campo vazio. O resultado previsto é “Teste” seguido de “Teste local.” no mesmo trecho. O app não envia a mensagem. [Como configurar e testar](VozCapital-fonte/LIVE.md).

O aplicativo fixa o destino antes de abrir o microfone e espera a confirmação de cada atualização por até 360 ms, sem repetir uma escrita incerta. A inserção padrão usa a Acessibilidade. A opção de digitação Unicode, desativada por padrão, entrega somente o texto final. Ela requer que o foco permaneça na mesma caixa até o último bloco. A atualização de prévias passou em testes controlados. A caixa real do Codex ainda precisa de validação. Windows e Linux fazem a inserção ao finalizar.

O [servidor MCP](VozCapital-fonte/CLI.md#transcrever-uma-amostra-autorizada) oferece o Whisper local ao cliente apenas com `--allow-transcribe ARQUIVO`. O operador escolhe um WAV de até 60 segundos e 16 MiB ao iniciar o processo. O cliente recebe a transcrição e não pode trocar o arquivo.

## Comece com uma amostra

O repositório contém código, testes, ícone e exemplos sintéticos. Os modelos e os executáveis são obtidos separadamente. Para uma primeira transcrição, use Rust estável com Cargo e siga as instruções a partir da raiz do repositório. No Mac, instale também as ferramentas de linha de comando do Xcode.

1. Baixe os três arquivos do [Whisper Base](https://huggingface.co/openai/whisper-base/tree/e37978b90ca9030d5170a5c07aadb050351a65bb) para a pasta `model` na raiz. Os nomes são `model.safetensors`, `config.json` e `tokenizer.json`.
2. Confira os [hashes e as revisões dos modelos](Referencias/Modelo.md).
3. Em Bash ou Zsh, execute o comando abaixo. O primeiro build precisa obter as dependências do Cargo.

```bash
export VOZ_MODEL="$PWD/model"
cargo run --release --locked --manifest-path VozCapital-fonte/Cargo.toml -p vozcapital -- transcribe Exemplo.wav pt
```

A frase do exemplo é “Hoje eu vou caminhar pela cidade e tomar um café com meus amigos.”

## Montar o aplicativo no Mac

Para o pacote completo, crie `llm` na raiz. Na [lista de modelos](Referencias/Modelo.md), obtenha o GGUF Q4_K_M do Qwen e o tokenizer correspondente. Salve-os como `llm/model.gguf` e `llm/tokenizer.json`. Confira os hashes antes de compilar.

```bash
export VOZ_MODEL="$PWD/model"
export VOZ_LLM="$PWD/llm"
cd VozCapital-fonte
bash empacotar.sh
cargo test --release --locked --workspace
open ../VozCapital.app
```

O aplicativo usa assinatura local de teste. Em **Ditado**, escolha **Original** e o idioma. Clique em **Iniciar ditado**, fale e clique em **Parar**. Para ditar em outro aplicativo, confira as permissões de Microfone e Acessibilidade. Por padrão, o histórico pode incluir gravações e texto sem criptografia própria. Revise **Ajustes → Privacidade** antes de usar dados pessoais.

## Recursos e validação

- Histórico pesquisável, vocabulário, substituições, modos e tradução para inglês.
- Reuniões com fontes separadas, notas, resumo, edição de turnos, agenda ICS e agrupamento experimental de vozes. Confirme as palavras e os nomes antes de compartilhar.
- Recorte e anotação de imagens, controle pelo terminal e servidor MCP local.

| Plataforma | Escopo verificado |
| --- | --- |
| macOS Apple Silicon | Execução da interface e importação de arquivos sintéticos. A captura com dispositivo físico e a colagem em editores exigem validação local. |
| Linux x64 | Linha de comando em emulação. [Dependências e limitações](Linux/LEIA-ME.md). |
| Windows x64 | Compilação cruzada e inspeção do executável. [Instruções para Windows](Windows/LEIA-ME.md). |

[Manual](VozCapital-fonte/README.md) · [CLI e MCP](VozCapital-fonte/CLI.md) · [Cenários de teste](Como-testar.md) · [Modelos e licenças de terceiros](Referencias/Modelo.md)
