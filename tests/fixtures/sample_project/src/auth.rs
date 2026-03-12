// @req FR-AUTH-001
fn login(email: &str, password: &str) -> Result<String, String> {
    // Stub: authenticate and return JWT
    Ok(format!("jwt_token_for_{email}"))
}

// @req FR-AUTH-002
fn request_password_reset(email: &str) -> Result<(), String> {
    // Stub: send reset email
    println!("Sending reset email to {email}");
    Ok(())
}