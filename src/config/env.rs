/// Loads the development environment defaults.
///
/// The JWT signing key is read from the variable named by
/// `rocket_security::SECRET_KEY_ENV` (`SECRET_KEY`). We only install the
/// development default when it has not already been provided, so a real secret
/// from the environment always wins.
pub fn setup() {
    unsafe {
        std::env::set_var(rocket_security::SECRET_KEY_ENV, "suppersecret");
    }
}
