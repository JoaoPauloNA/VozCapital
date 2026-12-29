# Modelo de voz

A versão de teste usa [OpenAI Whisper Base multilíngue](https://huggingface.co/openai/whisper-base/tree/e37978b90ca9030d5170a5c07aadb050351a65bb). O repositório do modelo identifica a licença Apache 2.0. O [projeto Whisper](https://github.com/openai/whisper) inclui o aviso MIT da OpenAI. Os dois textos acompanham este documento.

Para reproduzir a distribuição, obtenha os três arquivos da revisão indicada. Confira os valores SHA-256 antes de montar o pacote.

| Arquivo | SHA-256 |
| --- | --- |
| model.safetensors | `07cadb9f25677c8d50df603e66a98fbd842cce45047139baeb16e6219a1e807b` |
| config.json | `a153c53883a6799b6f056b4a8d1a515c9926d03994682ba88a7616618d7da0c1` |
| tokenizer.json | `27fc476bfe7f17299480be2273fc0608e4d5a99aba2ab5dec5374b4482d1a566` |

O reconhecimento pode errar nomes, números, pontuação ou trechos com ruído. Revise o texto antes de usá-lo.

## Modelo de linguagem para processamento local

A nova implementação utiliza o [Qwen2.5-0.5B-Instruct em GGUF](https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/tree/9217f5db79a29953eb74d5343926648285ec7e67) e o [tokenizador do modelo de instruções](https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct/tree/7ae557604adf67be50417f59c2c2f167def9a775). A licença do modelo está em [Qwen-LICENSE.txt](Qwen-LICENSE.txt).

| Arquivo de origem | SHA-256 |
| --- | --- |
| qwen2.5-0.5b-instruct-q4_k_m.gguf | `74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db` |
| tokenizer.json do Qwen | `c0382117ea329cdf097041132f6d735924b697924d6f6fc3945713e96ce87539` |

O Qwen é um modelo pequeno. Confira nomes, datas, valores, decisões e atribuições de tarefas no texto reconhecido antes de utilizar uma versão reescrita ou um resumo.
