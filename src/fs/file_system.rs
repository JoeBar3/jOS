use alloc::string::ToString;

/* 
The operating system is currently going to be using an in-memory file system,
This application binaries will be hardcoded into the kernel image, this table
will store a pointer to them along with their name.
*/
pub const ROOT_IDX: usize = 0;

/*
This implementation has coarse-grained locking for simplicity,
THIS IS A MASSIVE PERFORMANCE BOTTLENECK AND WILL BE REMOVED AT SOME POINT.
*/
pub static FILE_SYSTEM: crate::utils::mutex::SimpleMutex<Option<FileSystem>> = crate::utils::mutex::SimpleMutex::new(None);


#[repr(align(512))]
struct AlignedTarData {
    data: [u8; include_bytes!("../ramfs.tar").len()]
}

static TAR_DATA_WRAPPER: AlignedTarData = AlignedTarData {
    data: *include_bytes!("../ramfs.tar"),
};

pub static TAR_DATA: &[u8] = &TAR_DATA_WRAPPER.data;

pub struct FileSystem {
    fs_tree: alloc::vec::Vec<super::fs_tree::FSTreeNode>,
    inodes: alloc::vec::Vec<super::inode::Inode>,
}

impl FileSystem {
    pub fn init() -> Self {
        let mut fs_tree_vec: alloc::vec::Vec<super::fs_tree::FSTreeNode> = alloc::vec::Vec::new();
        let mut inode_vec: alloc::vec::Vec<super::inode::Inode> = alloc::vec::Vec::new();
        let tree_root: super::fs_tree::FSTreeNode = super::fs_tree::FSTreeNode::new("/".to_string(), None, None);

        fs_tree_vec.push(tree_root);

        let mut curr_offset: usize = 0;
        while curr_offset < TAR_DATA.len() {
            // Check for directory
                let tar_header_ptr = unsafe { TAR_DATA.as_ptr().add(curr_offset) as *mut super::tar_header_frame::TarHeaderFrame };
                let tar_header_ref = unsafe { &*tar_header_ptr };

                if tar_header_ref.raw_name()[0] == 0 {
                    break;
                }

                let raw_name = tar_header_ref.file_name().unwrap_or("");

                let path: alloc::vec::Vec<&str> = raw_name.split("/").filter(|s| !s.is_empty() && *s != ".").collect();

                if path.is_empty() {
                    let size = tar_header_ref.file_size();
                    curr_offset += 512 + ((size + 511) & !511);
                    continue;
                }

                let mut current_path_idx = 0;
                let final_part = path.len() - 1;

                for (i, part) in path.into_iter().enumerate() {
                    let curr_node = fs_tree_vec[current_path_idx].child_idx(part);

                    match curr_node {
                        Some(child_idx) => {current_path_idx = *child_idx},
                        
                        None => {
                            let mut new_inode_idx: Option<usize> = None;

                            if i == final_part && tar_header_ref.file_type() == super::tar_header_frame::FileType::NormalFile {
                                let file_size = tar_header_ref.file_size();
                                let data_ptr = unsafe { core::slice::from_raw_parts(TAR_DATA.as_ptr().add(curr_offset + 512), file_size) };
                                let inode = super::inode::Inode::new(data_ptr,file_size, super::permissions::Permission::ReadOnly);
                                new_inode_idx = Some(inode_vec.len());
                                inode_vec.push(inode);
                            }

                            let node_idx = fs_tree_vec.len();
                            let node = super::fs_tree::FSTreeNode::new(part.to_string(), Some(current_path_idx), new_inode_idx);

                            fs_tree_vec.push(node);

                            fs_tree_vec[current_path_idx].add_child_idx(part.to_string(), node_idx);

                            current_path_idx = node_idx;
                        } 
                    }

                }

                let size = tar_header_ref.file_size();
                curr_offset += 512 + ((size + 511) & !511);

        }

        // Add home dir
        let node = super::fs_tree::FSTreeNode::new("home".to_string(),Some(0), None);
        let idx = fs_tree_vec.len();
        fs_tree_vec[0].add_child_idx("home".to_string(), idx);
        fs_tree_vec.push(node);

        Self {
            fs_tree: fs_tree_vec, 
            inodes: inode_vec, 
        }
    }

    pub fn add_node(name: alloc::string::String, node_type: super::tar_header_frame::FileType, data: &'static u8, size: usize) {

    }

    // TODO Later!
    /*pub fn delete_node(name: alloc::string::String) {

    }*/

    // Searches the file system for the filename and returns the pointer to the data and its size if it exists.
    pub fn get_ptr(&self, filename: &str) -> Option<(&'static [u8], usize)> {
        let path: alloc::vec::Vec<&str> = filename.split("/").filter(|s| !s.is_empty()).collect();

        if path.is_empty() {
            return None;
        }

        let mut current_path_idx = 0;

        for (i, part) in path.into_iter().enumerate() {
            let curr_node = self.fs_tree[current_path_idx].child_idx(part);
            match curr_node {
                Some(child_idx) => {current_path_idx = *child_idx},
                        
                None => { return None; }
            }
        }
        let inode_idx = self.fs_tree.get(current_path_idx)?.inode_idx?;
        let inode = self.inodes.get(inode_idx)?;
        return Some((inode.data_ptr(), inode.size()))
    }

    // Adds the file to the file system and the pointer to it and its size if the data is successfully created.
    pub fn set_ptr(filename: &str) -> Option<(&'static [u8], usize)> {
        None
    }

    pub fn read(f_ptr: *const u8, buffer: &mut [u8], bytes: usize) -> Result<alloc::vec::Vec<u8>, super::file_error::FileError> {
        Err(super::file_error::FileError::FileNotFound)
    }

    pub fn write(fd: usize, buffer: &mut [u8], bytes: usize) -> Result<usize, super::file_error::FileError> {
        Err(super::file_error::FileError::FileNotFound)
    }
}

pub fn copy_file_to_mem(file_ptr: &[u8], frame_tracker: &mut crate::memory::frame_tracker::FrameTracker) -> Option<()> {
    let num_pages = (file_ptr.len() + crate::memory::memory::PAGE_SIZE - 1) / crate::memory::memory::PAGE_SIZE;
    let last_page_offset = file_ptr.len() % crate::memory::memory::PAGE_SIZE;

    for _i in 0..num_pages {
        frame_tracker.alloc()?;
    }

    let mut curr_offset = 0;
    let frames = frame_tracker.frames_ref();
    for i in 0..num_pages - 1 {
        unsafe { core::ptr::copy_nonoverlapping(&file_ptr[curr_offset], crate::memory::memory_map::k_phys_addr_to_virt_addr(frames[i]), crate::memory::memory::PAGE_SIZE) }
        curr_offset += crate::memory::memory::PAGE_SIZE;
    }
    unsafe { core::ptr::copy_nonoverlapping(&file_ptr[curr_offset], crate::memory::memory_map::k_phys_addr_to_virt_addr(frames[num_pages-1]), last_page_offset) }

    return Some(());
}