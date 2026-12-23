pub fn project_rev() -> u32 {
    26
}

pub fn validate_amount(amount: i128) -> Result<i128, &'static str> {
    if amount <= 0 {
        return Err("amount must be positive");
    }
    Ok(amount)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_validate() {
        assert_eq!(validate_amount(100), Ok(100));
    }
}
