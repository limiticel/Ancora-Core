# Clean Architecture

created by Robert C. Martin.
```
Ancora-core
├── api
│   ├── routes
│   └── controllers
├── domain
│   ├── accounts
│   ├── ledger
│   ├── credit
│   ├── cards
│   └── customers
├── application
│   ├── use_cases
│   └── services
├── infrastructure
│   ├── database
│   ├── repositories
│   ├── queue
│   └── external_clients
├── events
│   ├── producers
│   └── outbox
└── shared
    ├── errors
    ├── config
    └── security
```