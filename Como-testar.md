# VozCapital · testes no computador

Use estes cenários com o aplicativo compilado. O [guia de compilação](README.md) descreve como preparar os modelos. As instruções de ZIP se aplicam a pacotes prontos para teste.

## Qual versão abrir

| Sistema | Como abrir | O que foi verificado |
| --- | --- | --- |
| macOS em Apple Silicon | Abra VozCapital.app. A assinatura é local. | Janela do app e importação de áudio em Mac. |
| Windows x64 | Extraia o ZIP e abra VozCapital.exe. | Formato e arquitetura do executável. Ainda precisa de teste nativo. |
| Linux x64 | Extraia o ZIP. Consulte LEIA-ME.md para as bibliotecas e execute `./VozCapital`. | Diagnóstico e comandos em emulação Blink. Ainda precisa de teste gráfico nativo. |

Mantenha as pastas `model` e `llm` ao lado do executável quando usar os ZIPs. No Mac elas ficam dentro do aplicativo. O teste inicial usa uma gravação sintética e dispensa conta, acesso ao microfone e conexão com a internet.

## Primeiro teste sem microfone

1. Abra a versão do seu sistema. Se usar um ZIP, extraia a pasta inteira antes de abrir o programa.
2. Selecione o idioma português e o modo Original. Use **Importar mídia** e escolha **Exemplo.wav**.
3. Confira o resultado esperado, “Hoje eu vou caminhar pela cidade e tomar um café com meus amigos.”
4. Abra os detalhes, copie o texto, feche o aplicativo e abra de novo. Com o histórico ligado, a entrada deve permanecer.

## Teste em editor

Abra um documento vazio. Confira o microfone selecionado e o atalho. Comece pelo botão de gravação para verificar o sinal. Em seguida, deixe o cursor no editor e use o atalho para ditar uma frase curta. Confira se ela aparece uma única vez no campo correto. Não mude de campo durante o processamento. Verifique também a cópia manual. No Mac, a inserção automática depende de Acessibilidade.

## Privacidade e revisão

O reconhecimento e a reescrita rodam localmente. Por padrão, o histórico guarda texto e áudio em disco sem criptografia própria. Também pode guardar desenhos. Use dados de exemplo até revisar os ajustes de armazenamento. Peça permissão aos participantes antes de registrar uma reunião. Compare os resumos com as falas originais antes de usar decisões, nomes e prazos.

O modo de tradução do Whisper traduz para inglês. A qualidade do modelo pequeno de reescrita varia. Repita o teste com o modo Original se precisar de uma transcrição sem reescrita.

## Teste de reunião com duas fontes

Em **Reuniões**, use **Importar duas fontes**. Selecione, nessa ordem, os arquivos `1-Microfone.aiff` e `2-Sistema.aiff` da pasta `Exemplo-reuniao`. As duas falas são sintéticas. Na primeira, confira a reunião das 9 horas e a compra de 20 cadeiras. Na segunda, confira o envio do orçamento até sexta-feira e a entrega prevista para segunda-feira.

Examine os turnos antes de ler o resumo. Esta amostra testa a divisão por fonte de áudio. Use o próximo teste para avaliar as vozes no mesmo canal.

## Teste de vozes em um único arquivo

Em **Reuniões**, marque **Agrupar vozes por turnos** e escolha **Importar arquivo de reunião**. A amostra `3-Duas-vozes.wav` alterna duas vozes sintéticas em três turnos. A primeira voz retorna no terceiro trecho. O controle `4-Uma-voz.wav` tem três trechos da mesma voz.

Os números indicam grupos de som parecidos. Não revelam a identidade de quem falou. Ruído, vozes semelhantes e falas simultâneas podem confundir o agrupamento. Confira antes de atribuir um nome. No teste de duas vozes, o programa agrupou os turnos como 1, 2, 1 e errou palavras da segunda fala.

## Agenda de demonstração

Em **Reuniões → Importar agenda ICS**, escolha `Exemplo-reuniao/Agenda-exemplo.ics`. Faça o teste com uma agenda vazia. A importação substitui a lista de eventos futuros do VozCapital. O arquivo contém dois eventos fictícios em janeiro de 2027, com início em 7 de janeiro às 13h UTC e 11 de janeiro às 18h UTC. A exibição deve refletir o fuso do computador. Escolha **Vincular** antes de importar uma reunião e confira o título depois. Os eventos deixam de aparecer na lista de próximos compromissos após as datas indicadas.

## Anotar uma imagem

Em **Desenho**, importe uma imagem sem dados pessoais. Use **Recortar região**, faça uma anotação, desfaça o último traço e exporte o PNG. Para salvar a anotação junto da transcrição, revise a prévia e anexe a imagem. No Windows use uma imagem salva pela ferramenta de recorte. No Linux a seleção de uma região da tela depende do GNOME Screenshot ou do Spectacle.
