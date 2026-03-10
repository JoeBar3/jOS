/*
    This is a variation of the linked list node,
    It stores the pointer to the next node inside the data, as this will be overwritten.
*/
pub struct AllocListNode {
    next: *mut AllocListNode,
}

impl AllocListNode {
    pub const fn new() -> Self {
        Self {
            next: core::ptr::null_mut()
        }
    }

    pub fn get_next(&self) -> *mut AllocListNode {
        self.next
    }

    pub fn set_next(&mut self, next: *mut AllocListNode) {
        self.next = next;
    }
}