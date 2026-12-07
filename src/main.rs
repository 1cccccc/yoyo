use internal::config::system::SystemConfig;

pub mod config;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error+Send + Sync>> {
    internal::config::init::< config::AppConfig > (None)?;
    let config = internal::global::GLOBAL_CONFIG.get().and_then(|val|val.downcast_ref::<SystemConfig<config::AppConfig>>()).unwrap();

    internal::database::connect(&config.database).await?;

    let user = internal::repository::sys_user::find_by_id(1).await?;

    println!("{:#?}",user);

    Ok(())
}