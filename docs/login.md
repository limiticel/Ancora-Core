# arq from login
```
src/
├── api/
│   ├── routes/
│   │   └── auth_routes.rs
│   └── controllers/
│       └── auth_controller.rs
│
├── domain/
│   ├── auth/
│   │   ├── entities/
│   │   │   └── refresh_token.rs
│   │   ├── value_objects/
│   │   │   └── password_hash.rs
│   │   └── repositories/
│   │       └── refresh_token_repository.rs
│   │
│   └── users/
│       ├── entities/
│       │   └── user.rs
│       └── repositories/
│           └── user_repository.rs
│
├── application/
│   └── use_cases/
│       └── auth/
│           ├── login.rs
│           ├── refresh_token.rs
│           └── logout.rs
│
├── infrastructure/
│   ├── repositories/
│   │   ├── postgres_user_repository.rs
│   │   └── postgres_refresh_token_repository.rs
│   └── security/
│       ├── jwt_service.rs
│       └── password_hasher.rs
│
└── shared/
    └── errors/
```
# flow
```
POST /auth/login
↓
auth_controller
↓
LoginUseCase
↓
UserRepository get user
↓
PasswordHasher validate password
↓
JwtService generate access_token
↓
RefreshTokenRepository save refresh_token
↓
return tokens
```