// Maybe generalise later but not now.
fn convert_to_string(val: u64, buf: &mut[u8]) -> &str {
    let mut stack: super::static_stack::StaticStack<u8, 20> = super::static_stack::StaticStack::<u8, 20>::new(0);
    unsafe{
        core::str::from_utf8_unchecked(buf)
    }
}