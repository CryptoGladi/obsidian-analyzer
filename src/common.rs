pub fn ignore_errors<T, E>(result: Result<T, E>) -> Option<T>
where
    E: std::error::Error,
{
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            log::error!("Have error: {}", error.to_string());
            None
        }
    }
}
