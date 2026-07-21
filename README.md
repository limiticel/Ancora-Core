# Ancora Financeira

API em Rust para um core bancario em construcao, organizada com principios de Clean Architecture. O objetivo do projeto e separar regra de negocio, casos de uso, adaptadores de infraestrutura e camada HTTP de forma clara e testavel.

## Status

O projeto ainda esta em desenvolvimento. No momento, o fluxo de login esta sendo construido passo a passo.

Ja existe:

- estrutura inicial em camadas;
- configuracao de banco via `.env`;
- PostgreSQL local com Docker;
- entidade `User`;
- contratos de `UserRepository`, `PasswordHasher` e `JwtService`;
- caso de uso de login;
- adaptadores iniciais/provisorios;
- Axum como framework HTTP;
- `AppState` compartilhado;
- rota provisoria `GET /auth/health`;
- collection e environment do Postman.

Ainda falta:

- controller real de autenticacao;
- rota `POST /auth/login`;
- Argon2 real para validacao de senha;
- JWT real;
- tratamento HTTP de erros;
- testes automatizados.

## Arquitetura

O projeto segue uma divisao inspirada em Clean Architecture:

```text
project/
  api/
    controllers/
    routes/
    state.rs
  application/
    services/
    use_cases/
  config/
  domain/
    users/
      entities/
      repositories/
  infrastructure/
    repositories/
    security/
  shared/
    errors/
  src/
    main.rs
```

### Camadas

`api`

Camada HTTP. Recebe requests, chama casos de uso e transforma respostas/erros em HTTP.

`application`

Casos de uso e contratos que a aplicacao precisa para trabalhar. Exemplo: `LoginUseCase`, `PasswordHasher`, `JwtService`.

`domain`

Entidades e contratos ligados ao negocio. Exemplo: `User` e `UserRepository`.

`infrastructure`

Implementacoes concretas. Exemplo: repositorio Postgres, hasher Argon2 e servico JWT.

`config`

Leitura de variaveis de ambiente e montagem de configuracoes da aplicacao.

`shared`

Tipos compartilhados, como erros da aplicacao.

## Requisitos

- Rust
- Cargo
- Docker
- Docker Compose
- Postman, opcional

## Banco de dados local

O PostgreSQL local fica em `docker/`.

Para subir:

```powershell
cd docker
docker compose up -d
```

Configuracao padrao:

```text
host: localhost
port: 5432
database: ancora_financeira
user: ancora
password: ancora_local_password
```

Para parar:

```powershell
cd docker
docker compose down
```

Para apagar dados locais e recriar o schema:

```powershell
cd docker
docker compose down -v
docker compose up -d
```

### PostgreSQL na nuvem, sem Docker

Para desenvolver sem instalar um banco local, crie um projeto gratuito no Neon
e copie a connection string exibida em **Connect**. No arquivo `project/.env`, use:

```env
DATABASE_URL=postgresql://usuario:senha@host.neon.tech/neondb?sslmode=require
JWT_SECRET=troque-por-um-segredo-longo-e-aleatorio
JWT_EXPIRATION_MINUTES=15
```

No SQL Editor do Neon, execute o conteúdo de
`docker/init/001_initial_schema.sql` uma vez para criar as tabelas. A URL do
banco contém senha e não deve ser enviada ao Git ou compartilhada.

## Variaveis de ambiente

Crie um arquivo `.env` dentro de `project/`. Para banco local, use:

```env
DB_DRIVER=postgres
DB_HOST=localhost
DB_PORT=5432
DB_NAME=ancora_financeira
DB_USER=ancora
DB_PASSWORD=ancora_local_password
JWT_SECRET=troque-por-um-segredo-longo-e-aleatorio
JWT_EXPIRATION_MINUTES=15
```

O projeto monta a string de conexao a partir desses campos.

## Executando

Na pasta `project/`:

```powershell
cargo check
```

Para iniciar a API:

```powershell
cargo run
```

Servidor local:

```text
http://127.0.0.1:3000
```

Rotas disponiveis:

```http
GET /auth/health
POST /auth/login
```

Resposta esperada:

```text
auth ok
```

No login, envie JSON com `email` e `password`. A senha salva em
`users.password_hash` deve estar no formato PHC do Argon2. Credenciais incorretas
e usuarios inativos retornam `401` sem revelar qual campo falhou.

## Postman

Na pasta `postman/` existem:

```text
postman/ancora-financeira.postman_collection.json
postman/ancora-financeira.postman_environment.json
```

Importe os dois no Postman.

A collection possui:

- `GET /auth/health`;
- `POST /auth/login`, preparado para quando a rota real existir;
- script para salvar `access_token` automaticamente no environment;
- exemplo de request protegido usando `Authorization: Bearer {{access_token}}`.

## Fluxo planejado do login

```text
POST /auth/login
  -> rota de autenticacao
  -> controller
  -> LoginUseCase
  -> UserRepository.find_by_email
  -> PasswordHasher.verify
  -> JwtService.generate_access_token
  -> resposta HTTP
```

O caso de uso depende apenas de contratos. As implementacoes concretas ficam na infraestrutura.

## Plano de desenvolvimento

O progresso do login esta sendo acompanhado em:

```text
plano_login.md
```

Esse arquivo e temporario e pode ser removido quando o fluxo estiver pronto.
