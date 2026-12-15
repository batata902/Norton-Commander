# Criando um módulo

Este guia explica como adicionar um módulo ao `ncom` usando a estrutura de
`src/modules/example.rs`.

## 1. Escolha onde colocar o módulo

Os módulos ficam em `ncom/src/modules/`. Um módulo simples pode ser um arquivo
Rust, como `meu_modulo.rs`. Se precisar de vários arquivos, crie um diretório
com um `mod.rs` e os arquivos auxiliares.

## 2. Declare o módulo

Adicione o módulo a `ncom/src/modules/mod.rs`. Para um arquivo
`meu_modulo.rs`, inclua:

```rust
pub mod meu_modulo;
```

Essa declaração permite que o módulo faça parte do crate e seja compilado.

## 3. Implemente o trait `Module`

Importe o trait e a macro de registro:

```rust
use crate::modules::traits::{Module, ModuleRegistry};
use crate::register;
```

Crie uma struct para guardar o estado do módulo e implemente um construtor que
retorne `Box<dyn Module>`. Esse construtor é usado pela macro `register!`:

```rust
pub struct MeuModulo;

impl MeuModulo {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self)
    }
}
```

Implemente os métodos assíncronos do trait:

```rust
#[async_trait::async_trait]
impl Module for MeuModulo {
    async fn init(&mut self, args: &[String]) {
        // Leia e valide os argumentos e prepare o estado do módulo.
        let _ = args;
    }

    async fn run(&mut self) -> Result<(), String> {
        // Execute o trabalho do módulo.
        Ok(())
    }
}
```

`init` recebe os argumentos fornecidos pelo chamador. No fluxo atual do
`ncom`, a fatia inclui o nome selecionado do módulo como primeiro elemento,
seguido dos argumentos da linha de comando. `run` retorna `Ok(())` quando a
execução termina com sucesso ou `Err(mensagem)` quando precisa informar uma
falha.

## 4. Registre o módulo

Ao final do arquivo do módulo, invoque `register!` com o tipo e o nome que será
usado para selecioná-lo:

```rust
register!(MeuModulo, "meu_modulo");
```

O nome é a chave usada pelo programa para localizar o módulo. Por exemplo,
com esse registro, o módulo é selecionado com `meu_modulo`.

## 5. Compile e execute

Na pasta `ncom`, compile o projeto:

```powershell
cargo check
```

Depois de compilar, execute o programa passando o nome registrado e, se
necessário, os argumentos do módulo:

```powershell
cargo run -- meu_modulo [argumentos]
```

Para um exemplo mínimo completo, consulte `src/modules/example.rs`.
