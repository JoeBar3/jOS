use alloc::string::ToString;

const SBRK_FAIL: u64 = !0;

pub fn sys_sbrk(trap_frame: &mut super::trap_frame::TrapFrame) {
    let mut scheduler_guard =crate::processes::scheduler::SCHEDULER.lock();
    let mut process_table_guard = crate::processes::process_table::PROCCESS_TABLE.lock();

    if let Some(scheduler) = &mut *scheduler_guard && let Some(process_table) = &mut *process_table_guard {
        let current_pid = scheduler.get_running();
        let current_pcb = process_table.process(current_pid);
        let heap_offset = current_pcb.current_heap_increment();
        let mut next_virt_addr = current_pcb.next_virt_addr();
        let increment = trap_frame.x0();

        crate::io::uart::write_string_uart(&trap_frame.x0().to_string());
        crate::io::uart::write_char_uart('\n' as u8);
        crate::io::uart::write_string_uart(&heap_offset.to_string());
        crate::io::uart::write_char_uart('\n' as u8);
        crate::io::uart::write_string_uart(&next_virt_addr.to_string());
        crate::io::uart::write_char_uart('\n' as u8);
        if increment == 0 {
            trap_frame.set_x0(heap_offset);
            crate::io::uart::write_string_uart(&trap_frame.x0().to_string());
            return;
        }

        let new_heap_offset = heap_offset + increment;

        if new_heap_offset >= crate::processes::process_control_block::STACK_VIRT_ADDR as u64 {
            trap_frame.set_x0(SBRK_FAIL);
            return;
        }

        let l0_tab = current_pcb.get_l0_table();
        // Check for alloc.
        let mut frame_tracker = crate::memory::frame_tracker::FrameTracker::new(current_pid);
        let mut virt_addrs: crate::alloc::vec::Vec<u64> = crate::alloc::vec::Vec::new();
        while new_heap_offset > next_virt_addr {
            let res = frame_tracker.alloc();
            match res {
                Some(_) => { 
                    virt_addrs.push(next_virt_addr);
                    next_virt_addr += crate::memory::memory::PAGE_SIZE as u64;
                }
                None => { trap_frame.set_x0(SBRK_FAIL); return; }
            }
        }
        let frames = frame_tracker.frames_ref().clone();
        for idx in 0..frames.len() {
            l0_tab.map(virt_addrs[idx] as usize, frames[idx] as usize, &mut frame_tracker, crate::memory::page_table::MappingType::READ_WRITE);
        }
        frame_tracker.clear();

        // Check for free.
        while new_heap_offset < next_virt_addr {
            let temp = next_virt_addr - crate::memory::memory::PAGE_SIZE as u64;
            if temp <= new_heap_offset {
                break;
            }
            next_virt_addr = temp;
            l0_tab.unmap(next_virt_addr as usize);
        }

        current_pcb.set_current_heap_increment(new_heap_offset);
        current_pcb.set_next_virt_addr(next_virt_addr);
        trap_frame.set_x0(heap_offset);
        crate::io::uart::write_string_uart(&trap_frame.x0().to_string());
        crate::io::uart::write_char_uart('\n' as u8);

    } else {
        trap_frame.set_x0(SBRK_FAIL);
    }
}