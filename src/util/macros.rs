#[macro_export]
macro_rules! unwrap_or_abort {
    ($result:expr, $msg:literal) => {
        $result.unwrap_or_else(|err| {
            error!("{}: {:?}", $msg, err);
            abort()
        })
    };
}
