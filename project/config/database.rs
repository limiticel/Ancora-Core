#[derive(Clone)]

pub enum DatabaseDriver
{
    Postgres,
    Mysql,
    Sqlite,
}


#[derive(Clone)]
pub struct DatabaseConfig
{
    pub driver: DatabaseDriver,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
}


impl DatabaseConfig
{
    pub fn url(&self) -> String{
        match self.driver{
            DatabaseDriver::Postgres => format!(
                "postgres://{}:{}@{}:{}/{}",
                self.username,
                self.password,
                self.host,
                self.port,
                self.database
            ),
            DatabaseDriver::Mysql => format!(
                "mysql://{}:{}@{}:{}/{}",
                self.username,
                self.password,
                self.host,
                self.port,
                self.database
            ),
            DatabaseDriver::Sqlite => format!("sqlite://{}", self.database),
        }
    }
}

impl DatabaseConfig
{
    pub fn from_env() -> Self{
        dotenvy::dotenv().ok();


        let driver = std::env::var("DB_DRIVER")
            .unwrap_or_else(|_| "postgres".to_string());
        
        let driver = match driver.as_str()
        {
            "postgres" => DatabaseDriver::Postgres,
            "mysql" => DatabaseDriver::Mysql,
            "sqlite"=> DatabaseDriver::Sqlite,
            _ =>panic!("DB_DRIVER invalido"),
        };


        Self {
            driver,
            host: std::env::var("DB_HOST").unwrap_or_else(|_| "localhost".to_string()),
            port: std::env::var("DB_PORT")
                .unwrap_or_else(|_| "5432".to_string())
                .parse()
                .expect("DB_PORT invalido"),

            database: std::env::var("DB_NAME").expect("DB_NAME nao definido"),
            username: std::env::var("DB_USER").expect("DB_USER nao definido"),
            password: std::env::var("DB_PASSWORD").expect("DB_PASSWORD nao definido")
        }
    }
}