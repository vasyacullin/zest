# Executar o Zest no Android

[Zest](README.md) · [Documentação](index.md) · [English](../android.md) · [Русский](../ru/android.md) · [简体中文](../zh-CN/android.md) · [Español](../es/android.md) · [日本語](../ja/android.md) · **Português (Brasil)**

**Nesta página** · [Compilar o exemplo](#compilar-o-exemplo) · [Reutilizar o hospedeiro](#reutilizar-o-hospedeiro) · [Repetir os testes no emulador](#repetir-os-testes-no-emulador)

O [ponto de entrada do Android](../../demos/android/src/lib.rs) executa o mesmo [diário](../../demos/adaptive/src/app.rs) da demonstração de desktop. As notas ficam na memória. O aplicativo dispensa permissões de rede e de armazenamento.

<img src="../android.png" width="300" alt="Diário ilustrado no Android 15 com busca, filtros, notas e botão de nova entrada">

## Compilar o exemplo

Instale Rust 1.95 ou posterior, um JDK, Android SDK Platform 35, Build Tools 35, platform-tools e Android NDK. Aponte `ANDROID_HOME` para a pasta do SDK e `ANDROID_NDK_ROOT` para o NDK escolhido. Adicione `adb` a `PATH`. Na raiz do workspace, compile o exemplo com a ponte nativa de texto e acessibilidade ou com a NativeActivity padrão.

### Editor nativo e TalkBack

No Windows, defina `JAVA_HOME` como o diretório do JDK. O [script de empacotamento de depuração](../../demos/android/build-native.ps1) usa `cargo-ndk`, SDK Build Tools 35.0.0 e uma chave de assinatura de depuração local. Escolha o emulador em `adb devices` e substitua o número de série do exemplo.

```powershell
rustup target add x86_64-linux-android aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
.\demos\android\build-native.ps1 -Abi x86_64
# Add -NativeTheme to follow Android colors and type scale.
# Select -Abi arm64-v8a for an ARM64 build.
adb -s emulator-5554 install -r target/android-native/x86_64/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/org.zestui.ZestActivity
```

Para um telefone, escolha `-Abi arm64-v8a` e use o caminho do APK exibido. Os dois métodos usam o mesmo ID de aplicativo e chaves de depuração diferentes. Use um dispositivo de teste limpo ou assine as duas compilações com a mesma chave.

Para uma compilação própria, inclua [ZestActivity.java](../../crates/zest-platform/android/org/zestui/ZestActivity.java) no aplicativo Android e registre `org.zestui.ZestActivity` como no [manifesto](../../demos/android/AndroidManifest.xml). Ao reduzir o código, preserve o nome da classe e os métodos `zestPublish`, `zestPoll` e `zestSystemBars`. Mantenha o nome da biblioteca nativa igual ao destino `cdylib`. Conserve `uiMode` e `fontScale` em `android:configChanges` para que a atividade atual receba mudanças de aparência. O tema nativo lê ambos os valores dos recursos do Android sem recriar o editor.

O campo em foco usa um `EditText` real. O IME gerencia a composição, as alças de seleção, a lupa e o menu de edição do sistema. Antes de atualizar o buffer do Zest, as posições UTF-16 são validadas e convertidas em deslocamentos de bytes UTF-8. O adaptador representa os nós semânticos visíveis como vistas Android para o TalkBack. Dê nomes e valores semânticos aos controles próprios. Um modal aberto limita a árvore exposta. As ações levam a identidade do alvo, então uma ação atrasada não edita um controle que o substituiu com a mesma chave.

Para verificar manualmente, foque a busca, digite uma palavra no teclado virtual, mantenha o toque para selecioná-la, recorte e cole. Confira se a lista muda. Com `-NativeTheme`, digite na busca, aumente o texto do sistema, ative o modo escuro e gire o emulador com o teclado visível. Continue digitando e restaure as configurações. O campo deve manter o foco e o conteúdo. O painel de detalhes deve acompanhar a aparência nas duas orientações.

Com o TalkBack ativo, explore os botões de filtro, ative um e confira a lista novamente. Use `adb shell uiautomator dump` para inspecionar os nós nativos independentemente da saída de voz.

Para executar o [teste de instrumentação](../../demos/android/tests/TestJournal.java), instale antes o APK nativo de depuração. Os comandos iniciam um novo processo do diário em um emulador descartável. O teste cobre rolagem, ativação de filtro, edição nativa e seleção UTF-16 que abrange um emoji. Também funciona com o TalkBack ativo.

```powershell
.\demos\android\build-native.ps1 -TestOnly
adb -s emulator-5554 install -r target/android-native/tests/zest-test.apk
adb -s emulator-5554 shell am instrument -w -r org.zestui.journal.test/org.zestui.TestJournal
```

Quando passa, o teste imprime `PASS` e `INSTRUMENTATION_CODE: -1`.

### NativeActivity padrão

Para um hospedeiro menor só em Rust, use [cargo-apk](https://github.com/rust-mobile/cargo-apk). Essa variante oferece suporte básico a teclas e à área de transferência e dispensa a ponte Java.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
cargo apk build -p zest-android --lib
```

Com o diretório padrão do Cargo, o APK de depuração fica em `target/debug/apk/zest-journal.apk` a partir da raiz do workspace. Inclui bibliotecas `arm64-v8a` e `x86_64` e os [avisos das fontes](../../assets/fonts/licenses) na pasta `assets`. Para compilar só a biblioteca do emulador, adicione `--target x86_64-linux-android`. O [manifesto](../../demos/android/Cargo.toml) define API mínima 26 e API de destino 35. O dispositivo também precisa de um driver Vulkan compatível.

Escolha o número de série do emulador em `adb devices`. Os comandos usam `emulator-5554` como exemplo.

```sh
adb -s emulator-5554 install -r target/debug/apk/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/android.app.NativeActivity
```

O [script de compilação](../../demos/android/build.rs) define alinhamento ELF de 16 KiB para a biblioteca compartilhada da demonstração, inclusive com NDK r27. Ao empacotar outro aplicativo, verifique o alinhamento do ELF e do APK com o [guia de tamanho de página do Android](https://developer.android.com/guide/practices/page-sizes). Para distribuição, use um ID próprio e sua configuração de assinatura.

## Reutilizar o hospedeiro

Na `cdylib` para Android, dependa de `zest` com o recurso `android`. Use o `android_main` do exemplo como ponto de entrada. Ele recebe o [AndroidApp do winit](https://docs.rs/winit/0.30.13/winit/platform/android/) e mantém uma referência global à atividade para serviços Java. O empréstimo inseguro do ponteiro fica no ponto de entrada do aplicativo. As bibliotecas usam Rust seguro. Evite trazer uma segunda versão de [android-activity](https://docs.rs/android-activity/0.6.1/android_activity/).

Passe aplicativo, atividade, `WindowOptions`, `Context` e a closure da tela a `zest::android::run`. Guarde o modelo nessa closure. O hospedeiro libera a superfície e os recursos da GPU na suspensão e os recria ao retomar. A suspensão também [libera os pixels de texto em cache](widgets.md#pressão-de-memória). Os avisos de memória do winit, quando disponíveis, fazem a mesma limpeza. A partir da [API 34 do Android](https://developer.android.com/reference/android/content/ComponentCallbacks#onLowMemory%28%29), a NativeActivity não recebe mais `onLowMemory`. A liberação de superfícies e caches em segundo plano independe desse aviso. Reiniciar o processo perde o modelo em memória. Salve dados persistentes no aplicativo conforme necessário.

- As [margens da janela](https://developer.android.com/develop/ui/views/layout/edge-to-edge) reservam espaço para barras do sistema, recortes e teclado virtual. Use `ui.viewport()` para escolher o layout e `ui.content_rect()` para posicionar em coordenadas de janela. O hospedeiro verifica se Voltar ocultou o teclado e evita redesenhar quando as margens não mudam.
- O campo solicita o teclado do sistema ao receber foco. O [editor nativo](#editor-nativo-e-talkback) adiciona seleção do sistema, IME e TalkBack ao suporte comum a toque e área de transferência.
- Depois que o teclado fecha, Voltar corresponde a `ui.escape_pressed()`. O exemplo fecha pop-ups, pergunta sobre edições pendentes, retorna à lista ou chama `ui.minimize()` na raiz.

## Repetir os testes no emulador

Use `cargo-ndk` para executar os testes de GPU da demonstração de desktop diretamente no shell do Android. O binário não tem Activity nem instala o APK. Ele verifica navegação por toque, reprodução de quadros e leitura de pixels em escala de 150% com Vulkan. Os comandos usam um emulador x86_64 dedicado com API 26 ou superior. Ajuste o número de série para o dispositivo de teste.

```sh
cargo install cargo-ndk --version 4.1.2 --locked
cargo ndk --platform 26 --target x86_64 rustc -p zest-adaptive --bin zest-adaptive --locked -- -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384
adb -s emulator-5554 push target/x86_64-linux-android/debug/zest-adaptive /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell chmod 700 /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell /data/local/tmp/zest-adaptive
```

Para verificar só a compilação cruzada de Rust, execute `cargo check -p zest-android --target aarch64-linux-android --locked`. Para testar a interface renderizada no Windows, use um emulador Android 15 x86_64 dedicado, desbloqueado, com gestos e o teclado claro padrão. O [teste em PowerShell](../../demos/android/emulator-smoke.ps1) reinicia a demonstração com NativeActivity padrão, digita em um rascunho, envia a atividade para segundo plano e retoma a edição. Verifica o estado de salvamento, o aviso de cancelamento, a rotação, o botão Voltar e a continuidade do processo. Confere o número de série e o nome do AVD antes de enviar entradas. O exemplo usa um AVD descartável chamado `zest_test`. As configurações de tela e teclado persistem nesse AVD.

```powershell
adb -s emulator-5554 shell wm size 540x1200
adb -s emulator-5554 shell wm density 210
adb -s emulator-5554 shell wm user-rotation lock 0
adb -s emulator-5554 shell settings put secure show_ime_with_hard_keyboard 1
.\demos\android\emulator-smoke.ps1 -Serial emulator-5554 -AvdName zest_test
```

O script lê cores sólidas nas capturas de tela em memória. Ele não roda em telefones. Os [testes sem janela](../../demos/adaptive/src/tests.rs) cobrem o mesmo modelo em outros tamanhos sem presumir um tema específico.
