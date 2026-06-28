# Banco de dados local

## Subir o PostgreSQL

Na pasta `docker`, execute:

```powershell
docker compose up -d
```

O banco fica disponivel em `localhost:5432` com os valores padrao definidos em `docker-compose.yml`.

Para alterar as credenciais locais, copie `.env.example` para `.env` e ajuste os valores.

## Parar o container

```powershell
docker compose down
```

## Reinicializar banco e schema

Os scripts de `init/` so sao executados quando o volume ainda nao existe. Para apagar os dados locais e executa-los novamente:

```powershell
docker compose down -v
docker compose up -d
```
