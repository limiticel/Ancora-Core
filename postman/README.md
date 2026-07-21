# Postman

Importe no Postman, nesta ordem:

1. `ancora-financeira.postman_environment.json`
2. `ancora-financeira.postman_collection.json`

Selecione o environment **Ancora Financeira - Local**, ajuste `login_email` e
`login_password` para um usuario existente e execute `Auth / Login`.

Quando o login tiver sucesso, o teste da requisicao salva automaticamente o
JWT na variavel `access_token` do environment.
