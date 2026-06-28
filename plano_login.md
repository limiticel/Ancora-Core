# Plano de Login

- [x] Mapear as responsabilidades de cada camada.

## Mapeamento

- API recebe: email e senha.
- Controller: valida/converte request e chama o use case.
- Use case: busca usuario, valida senha e gera token.
- Dominio/contratos: repositorio de usuario, hasher de senha e servico JWT.
- Infraestrutura: banco, hash e JWT.
- API responde: token e dados publicos do usuario, ou erro apropriado.

## Checklist

- [x] Definir os dados de entrada e saida do login.
- [x] Criar/ajustar os contratos necessarios.
  - [x] `UserRepository`
  - [x] `PasswordHasher`
  - [x] `JwtService`
- [x] Implementar o caso de uso de login.
- [x] Criar `AppError` para credenciais invalidas.
- [x] Criar entidade `User` no dominio.
- [x] Preparar configuracao de banco via `.env`.
- [x] Subir Postgres via Docker.
- [ ] Implementar os adaptadores de infraestrutura.
  - [x] `PostgresUserRepository`
  - [x] `ArgonPasswordHasher` provisorio
  - [x] `JwtTokenService` provisorio
  - [ ] Trocar senha provisoria por Argon2 real
  - [ ] Trocar token provisorio por JWT real
- [x] Adicionar Axum como framework HTTP.
- [x] Organizar inicializacao da aplicacao na `main`.
- [x] Criar estado compartilhado da aplicacao.
- [x] Criar rota provisoria de health para autenticacao.
- [x] Cadastrar rotas pelo `api/routes/mod.rs`.
- [x] Criar collection e environment do Postman.
- [ ] Criar o controller de autenticacao.
- [ ] Criar a rota real de login `POST /auth/login`.
- [ ] Tratar erros e respostas HTTP.
- [ ] Escrever e executar testes do fluxo.
- [ ] Validar manualmente o endpoint de login.
