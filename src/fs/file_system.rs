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

pub struct FileSystem {
    fs_tree: alloc::vec::Vec<super::fs_tree::FSTreeNode>,
    inodes: alloc::vec::Vec<super::inode::Inode>,
}

impl FileSystem {
    pub fn new() -> Self {
        Self {
            fs_tree: alloc::vec::Vec::new(), 
            inodes: alloc::vec::Vec::new() 
        }
    }

    pub fn init() {
        // Setup basic UNIX file structure,
    }

    pub fn add_file(name: alloc::string::String, data: &'static u8, size: usize) {

    }

    pub fn delete_file(name: alloc::string::String) {

    }

    pub fn read(fd: usize, buffer: &mut [u8], bytes: usize) -> Result<alloc::vec::Vec<u8>, super::file_error::FileError> {
        Err(super::file_error::FileError::FileNotFound)
    }

    pub fn write(fd: usize, buffer: &mut [u8], bytes: usize) -> Result<usize, super::file_error::FileError> {
        Err(super::file_error::FileError::FileNotFound)
    }
}