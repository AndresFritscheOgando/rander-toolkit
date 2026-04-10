// 5b95ea6d-fa21-4931-86d4-1a331c29ea30
// 4 bytes - 8 chars
// 2 bytes - 4 chars
// 2 bytes - 4 chars
// 2 bytes - 4 chars
// 5 bytes - 10 chars


pub fn generate_custom_uuid() -> String {
    // TODO: Implement custom UUID generation

    let mut result = String::new();

    // Add 4 bytes - 8 chars
    result.push_str(&format!("{:08x}", rand::random::<u32>()));
    
    // Add 2 bytes - 4 chars
    result.push_str(&format!("{:04x}", rand::random::<u16>()));
    
    // Add 2 bytes - 4 chars
    result.push_str(&format!("{:04x}", rand::random::<u16>()));
    
    // Add 2 bytes - 4 chars
    result.push_str(&format!("{:04x}", rand::random::<u16>()));
    
    // Add 5 bytes - 10 chars
    result.push_str(&format!("{:010x}", rand::random::<u64>() & 0xFFFFFFFFFF));
    
    format!("{}-{}-{}-{}-{}", 
        &result[0..8],
        &result[8..12],
        &result[12..16],
        &result[16..20],
        &result[20..30]
    )
}
