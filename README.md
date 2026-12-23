# Sentinel

Melhor bot do servidor Alfheim no Discord.

## Sobre o projeto

<img align="left" src="./profile.png" alt="Sentinel" width="240" />

A ideia do projeto é ser um bot para o servidor Alfheim no Discord focado em suporte e gerenciamento.

O projeto está sendo feito em Rust, utilizando a biblioteca [serenity](https://github.com/serenity-rs/serenity) com o framework [poise](https://github.com/serenity-rs/poise).

### Principais funções

→ Gerenciamento de tickets de suporte

→ Gerenciamento de tarefas da equipe

→ Gerenciamento de notas sobre usuários

## Configuração

Copie o arquivo `.env.example` para `.env`:

```shell
cp .env.example .env
```

E preencha as variáveis de ambiente:

```dotenv
DISCORD_TOKEN=SEU TOKEN AQUI
GUILD_ID=ID DO SERVIDOR AQUI
```

## Compilando

Agora você pode compilar o projeto:

```shell
cargo build
```

E rodar o bot:

```shell
cargo run
```
