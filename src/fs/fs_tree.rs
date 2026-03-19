use core::slice::SliceIndex;

// Represents the file system hierarchy.
pub struct FSTreeNode {
    pub name: alloc::string::String,
    pub parent_idx: Option<usize>,
    pub children_idxs: alloc::collections::BTreeMap<alloc::string::String, usize>,
    // Folders won't point to an inode.
    pub inode_idx: Option<usize>
}

impl FSTreeNode {
    pub fn new(new_name: alloc::string::String, new_parent_idx: Option<usize>, new_inode_idx: Option<usize>) -> Self {
        Self { 
            name: new_name, 
            parent_idx: new_parent_idx, 
            children_idxs: alloc::collections::BTreeMap::new(), 
            inode_idx: new_inode_idx 
        }
    }

    pub fn add_child_idx(&mut self, name: alloc::string::String, idx: usize) {
        self.children_idxs.insert(name, idx);
    }

    pub fn set_parent_idx(&mut self, parent_idx: usize) {
        self.parent_idx = parent_idx.into();
    }

    pub fn set_inode_idx(&mut self, inode_idx: usize) {
        self.inode_idx = inode_idx.into();
    }

    pub fn child_idx(&self, name: alloc::string::String) -> Option<&usize> {
        self.children_idxs.get(&name)
    }

    pub fn parent_idx(&self) -> Option<usize> {
        self.parent_idx
    }

    pub fn inode_idx(&self) -> Option<usize> {
        self.inode_idx
    }
}