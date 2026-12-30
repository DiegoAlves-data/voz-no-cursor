# Voz no Cursor

Ditado local em português para Windows 10/11 x64 com TinyASR. O pacote portátil inclui o programa e os modelos. Depois de extraído, funciona offline, em uma conta comum, sem instalador, serviço, Python ou GPU.

## Usar

1. Baixe o ZIP na [página de versões](https://github.com/DiegoAlves-data/voz-no-cursor/releases/latest) e extraia **todos os arquivos** para uma pasta sua.
2. Abra **Iniciar.cmd**. Aguarde a mensagem “Pronto”. Pode minimizar a janela.
3. Clique no campo de texto desejado. Pressione **Ctrl+Espaço** uma vez, fale e faça pausas entre frases. A janela do programa mostra as hipóteses do modelo. Os trechos confirmados entram no campo em foco.
4. Pressione **Ctrl+Espaço** novamente para concluir a última frase. O envio da mensagem fica a seu critério. Feche a janela do programa para sair.

Para ditar para o G4 OS ou o Codex, coloque o cursor no chat correspondente. O reconhecimento acontece no computador. O aplicativo de destino recebe texto como entrada de teclado. Também é possível ditar no prompt interativo do Codex CLI. O programa não registra áudio em disco e não solicita credenciais desses serviços.

Para iniciar uma tarefa diretamente no Codex, deixe o ditado aberto e execute **Enviar-ao-Codex.cmd**. Informe a pasta do projeto Git, dite ou escreva a tarefa e confirme o envio do texto. Essa opção usa o Codex CLI já autenticado, em modo de leitura. O ditado comum funciona também sem o CLI.

O Windows precisa permitir acesso ao microfone para aplicativos de desktop. Aplicações elevadas, campos protegidos e alguns editores podem recusar entrada simulada. Quando a janela ou o controle nativo perde o foco, a inserção fica suspensa até o próximo ditado. A transcrição fica visível no console. Campos diferentes dentro de uma mesma página podem compartilhar o controle nativo. Conclua o ditado antes de trocar de campo.

O pacote dispensa instalação e elevação. Políticas da organização para executar programas portáteis continuam aplicáveis.

## Desenvolvimento

Para recriar os atalhos depois de mover a pasta, execute **Criar-atalhos.vbs** no pacote extraído. O script aponta a Área de Trabalho e o menu Iniciar para a nova cópia. Para fixar, abra o menu de contexto do atalho e escolha **Fixar na barra de tarefas**.

O script `build.ps1` compila com Rust para Windows x64, empacota o modelo português e o detector de voz e executa um teste offline com áudio silencioso. Para executar o binário compilado, mantenha `modelo.tzf` e `silero.onnx` ao lado dele. Use `--self-test` para conferir o carregamento do modelo sem microfone.

Código da aplicação sob MIT. O pacote inclui modelos e biblioteca [TinyASR](https://github.com/dkaraush/tinyasr) sob Apache-2.0 e [Silero VAD](https://github.com/snakers4/silero-vad) sob MIT.
