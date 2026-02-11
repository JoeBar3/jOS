// Maybe generalise later but not now. This is only for unsigned vals!!!
# [unsafe(no_mangle)] // Temp for debugging.
pub fn convert_to_string(mut val: u64, buf: &mut[u8]) -> &str {
    let mut stack: super::static_stack::StaticStack<u8, 20> = super::static_stack::StaticStack::<u8, 20>::new(0);
    let mut buf_idx: usize = 0;
    loop {
        // Safe because value will be 0 to 9
        stack.push((val % 10) as u8);
        val = val/10;
        if val == 0 {
            break;
        }
    }
    while !stack.is_empty() {
        match stack.pop() {
            Some(val) => {
                buf[buf_idx] = val + 48;
                buf_idx += 1;
            }
            None => {
                break;
            }
        }

    }
    let slice: &[u8] = &buf[0..buf_idx];
    unsafe{
        core::str::from_utf8_unchecked(slice)
    }
}