use anchor_lang::prelude::*;

use crate::{errors::ErrorCode, state::global_config::MAX_ORDERS};

pub const NULL: u32 = u32::MAX;

#[account]
#[derive(InitSpace)]
pub struct Market {
    #[max_len(10)]
    pub symbol: String,
    pub oracle_pubkey: Pubkey,
    pub oracle_last_price: u64,
    pub oracle_last_updated_ts: u64,
    pub long: Pubkey,
    pub short: Pubkey,
    pub required_im: u64,
    pub maintenance_margin: u64,
    pub cum_funding_long: u64,
    pub cum_funding_short: u64,
    pub tick_size: u64,
    pub step_size: u64,
    pub min_order_notional: u64,
}

#[repr(C, packed)]
#[zero_copy]
pub struct SlabHeader {
    pub bump_index: u32,
    pub free_head: u32,
    pub root: u32,
    pub leaf_count: u32,
}

#[repr(C, packed)]
#[zero_copy]
#[derive(Default)]
pub struct SlabNode {
    pub price: u64,
    pub qty: u64,
    pub owner: Pubkey,
    pub order_id: u128,
    pub left: u32,
    pub right: u32,
    pub parent: u32,
    pub next: u32,
    pub margin: u64,
    pub leverage: u64,
}

#[account(zero_copy)]
#[repr(C, packed)]
pub struct LongOrderbook {
    pub header: SlabHeader,
    pub nodes: [SlabNode; MAX_ORDERS],
}

#[account(zero_copy)]
#[repr(C, packed)]
pub struct ShortOrderbook {
    pub header: SlabHeader,
    pub nodes: [SlabNode; MAX_ORDERS],
}

impl LongOrderbook {
    /// Returns the index of the best bid (highest price)
    pub fn best_index(&self) -> Option<u32> {
        let mut current = self.header.root;
        if current == NULL {
            return None;
        }
        loop {
            let right = self.nodes[current as usize].right;
            if right == NULL {
                return Some(current);
            }
            current = right;
        }
    }

    /// Get immutable reference to a node
    pub fn node(&self, idx: u32) -> &SlabNode {
        assert!(idx != NULL, "Tried to access NULL node");
        &self.nodes[idx as usize]
    }

    /// Get mutable reference to a node
    pub fn node_mut(&mut self, idx: u32) -> &mut SlabNode {
        assert!(idx != NULL, "Tried to access NULL node mutably");
        &mut self.nodes[idx as usize]
    }

    /// Insert a new node into the BST (by price)
    pub fn insert_node(&mut self, idx: u32) -> Result<()> {
        assert!(idx != NULL, "Yo, Idx can't be null!!");

        let new_order_id = self.nodes[idx as usize].order_id;

        if self.header.root == NULL {
            self.header.root = idx;
            self.header.leaf_count = 1;
            self.nodes[idx as usize].parent = NULL;
            self.nodes[idx as usize].left = NULL;
            self.nodes[idx as usize].right = NULL;

            return Ok(());
        }

        let mut current = self.header.root;
        let mut parent = NULL;

        while current != NULL {
            parent = current;
            let current_order_id = self.nodes[current as usize].order_id;

            if new_order_id < current_order_id {
                current = self.nodes[current as usize].left;
            } else {
                current = self.nodes[current as usize].right;
            }
        }

        self.nodes[idx as usize].parent = parent;
        self.nodes[idx as usize].left = NULL;
        self.nodes[idx as usize].right = NULL;

        let parent_order_id = self.nodes[parent as usize].order_id;
        if new_order_id < parent_order_id {
            self.nodes[parent as usize].left = idx;
        } else {
            self.nodes[parent as usize].right = idx;
        }

        self.header.leaf_count = self.header.leaf_count.saturating_add(1);

        Ok(())
    }

    /// Find a node by price (use order_id, because it's encoded with price and sequence!)
    pub fn find_by_order_id(&self, order_id: u128) -> Option<u32> {
        let mut current = self.header.root;

        while current != NULL {
            let node = &self.nodes[current as usize];

            if node.order_id == order_id {
                return Some(current);
            } else if order_id < node.order_id {
                current = node.left;
            } else {
                current = node.right;
            }
        }

        None
    }

    /// Remove a node from the BST and update links
    pub fn remove_node(&mut self, idx: u32) -> Result<()> {
        if idx == NULL {
            return Ok(());
        }

        let left = self.nodes[idx as usize].left;
        let right = self.nodes[idx as usize].right;

        if left == NULL && right == NULL {
            self.replace_in_parent(idx, NULL)?;
        } else if left == NULL {
            self.replace_in_parent(idx, right)?;
        } else if right == NULL {
            self.replace_in_parent(idx, left)?;
        } else {
            if let Some(succ) = self.successor(idx) {
                self.nodes[idx as usize].price = self.nodes[succ as usize].price;
                self.nodes[idx as usize].qty = self.nodes[succ as usize].qty;
                self.nodes[idx as usize].owner = self.nodes[succ as usize].owner;
                self.nodes[idx as usize].order_id = self.nodes[succ as usize].order_id;

                self.remove_node(succ)?;
            }
        }

        self.free_node(idx);

        self.header.leaf_count = self.header.leaf_count.saturating_sub(1);

        Ok(())
    }

    /// Helper for remove_node
    pub fn replace_in_parent(&mut self, idx: u32, new_child: u32) -> Result<()> {
        let parent = self.nodes[idx as usize].parent;

        if parent == NULL {
            self.header.root = new_child
        } else if idx == self.nodes[parent as usize].left {
            self.nodes[parent as usize].left = new_child;
        } else if idx == self.nodes[parent as usize].right {
            self.nodes[parent as usize].right = new_child;
        }

        if new_child != NULL {
            self.nodes[new_child as usize].parent = parent;
        }

        Ok(())
    }

    /// Allocate a free node (from free list or bump index)
    pub fn allocate_node(&mut self) -> Result<u32> {
        if self.header.free_head != NULL {
            let idx = self.header.free_head;
            self.header.free_head = self.nodes[idx as usize].next;
            self.nodes[idx as usize].next = NULL;
            return Ok(idx);
        }

        let idx = self.header.bump_index;
        if idx as usize >= self.nodes.len() {
            // TODO: fail the position for this particular user!
            return Err(error!(ErrorCode::SlabFull));
        }

        self.header.bump_index += 1;
        return Ok(idx);
    }

    /// Free a node (push back to free list)
    pub fn free_node(&mut self, idx: u32) {
        assert!(idx != NULL, "Can't free null index");

        self.nodes[idx as usize].next = self.header.free_head;
        self.header.free_head = idx;
    }

    /// Get the next node (in-order traversal successor)
    pub fn successor(&self, idx: u32) -> Option<u32> {
        if idx == NULL {
            return None;
        }

        let right = self.nodes[idx as usize].right;

        if right != NULL {
            let mut current = right;
            while self.nodes[current as usize].left != NULL {
                current = self.nodes[current as usize].left;
            }
            return Some(current);
        }

        let mut current = idx;
        let mut parent = self.nodes[current as usize].parent;

        while parent != NULL && current == self.nodes[parent as usize].right {
            current = parent;
            parent = self.nodes[current as usize].parent;
        }

        if parent == NULL {
            return None;
        } else {
            return Some(parent);
        }
    }

    /// Utility: whether this orderbook is empty
    pub fn is_empty(&self) -> bool {
        self.header.root == NULL
    }

    /// Utility: count active nodes
    pub fn active_count(&self) -> u32 {
        self.header.leaf_count
    }

    // Reduce the Quantity
    pub fn reduce_qty(&mut self, idx: u32, filled_qty: u64) -> Result<bool> {
        let node = self.node_mut(idx);

        require!(filled_qty <= node.qty, ErrorCode::InvalidQuantity);

        node.qty -= filled_qty;

        if node.qty == 0 {
            self.remove_node(idx)?;
            Ok(true) // Status: Fuck yeah, Success!!!
        } else {
            Ok(false) // Status: Partially filled :(
        }
    }

    pub fn match_down_to_price(
        &self,
        min_price: u64,
        mut remaining_qty: u64,
    ) -> Result<Vec<(u32, u64, u64, Pubkey)>> {
        let mut fills = Vec::new();
        let mut current_idx = self.best_index();

        while remaining_qty > 0 {
            let idx = match current_idx {
                Some(i) => i,
                None => {
                    break;
                }
            };

            let node = self.node(idx);

            if node.price < min_price {
                break;
            }

            let fill_qty = remaining_qty.min(node.qty);
            fills.push((idx, node.price, fill_qty, node.owner));
            remaining_qty -= fill_qty;
            if fill_qty < node.qty {
                break;
            }

            current_idx = self.successor(idx);
        }

        Ok(fills)
    }

    pub fn clear(&mut self) {
        self.header.leaf_count = 0;
        self.header.free_head = NULL;
        self.header.root = NULL;
        self.header.bump_index = 0;

        for node in self.nodes.iter_mut() {
            *node = SlabNode::default();
        }
    }
}

impl ShortOrderbook {
    /// Find the highest ask price (lowest in this case)
    pub fn best_index(&self) -> Option<u32> {
        let mut current = self.header.root;
        if current == NULL {
            return None;
        }
        loop {
            let left = self.nodes[current as usize].left;
            if left == NULL {
                return Some(current);
            }
            current = left;
        }
    }

    /// immutable reference to the node, find by index!
    pub fn node(&self, idx: u32) -> &SlabNode {
        assert!(idx != NULL, "Tried to access NULL node");
        &self.nodes[idx as usize]
    }

    /// mutable reference to the node, find by index!
    pub fn node_mut(&mut self, idx: u32) -> &mut SlabNode {
        assert!(idx != NULL, "Tried to access NULL node!");
        &mut self.nodes[idx as usize]
    }

    /// insert a node (call allocate first, which allocates a node with free space, and then call this to connect dots)
    pub fn insert_node(&mut self, idx: u32) -> Result<()> {
        assert!(idx != NULL, "Yo, Why the fuck is idx null here, nigga?");

        let new_order_id = self.nodes[idx as usize].order_id;

        if self.header.root == NULL {
            self.header.root = idx;
            self.header.leaf_count = 1;
            self.nodes[idx as usize].parent = NULL;
            self.nodes[idx as usize].left = NULL;
            self.nodes[idx as usize].right = NULL;

            return Ok(());
        }

        let mut current = self.header.root;
        let mut parent = NULL;

        while current != NULL {
            parent = current;
            let current_order_id = self.nodes[current as usize].order_id;

            if new_order_id < current_order_id {
                current = self.nodes[current as usize].left;
            } else {
                current = self.nodes[current as usize].right;
            }
        }

        self.nodes[idx as usize].parent = parent;
        self.nodes[idx as usize].right = NULL;
        self.nodes[idx as usize].left = NULL;

        let parent_order_id = self.nodes[parent as usize].order_id;

        if new_order_id < parent_order_id {
            self.nodes[parent as usize].left = idx;
        } else {
            self.nodes[parent as usize].right = idx;
        }

        self.header.leaf_count = self.header.leaf_count.saturating_add(1);

        Ok(())
    }

    /// find by order_id
    pub fn find_by_order_id(&self, order_id: u128) -> Option<u32> {
        let mut current = self.header.root;

        while current != NULL {
            let node = &self.nodes[current as usize];

            if node.order_id == order_id {
                return Some(current);
            } else if order_id < node.order_id {
                current = node.left;
            } else {
                current = node.right;
            }
        }

        None
    }

    /// remove the node
    pub fn remove_node(&mut self, idx: u32) -> Result<()> {
        if idx == NULL {
            return Ok(());
        }

        let left = self.nodes[idx as usize].left;
        let right = self.nodes[idx as usize].right;

        if left == NULL && right == NULL {
            self.replace_in_parent(idx, NULL)?;
        } else if left == NULL {
            self.replace_in_parent(idx, right)?;
        } else if right == NULL {
            self.replace_in_parent(idx, left)?;
        } else {
            if let Some(succ) = self.successor(idx) {
                self.nodes[idx as usize].price = self.nodes[succ as usize].price;
                self.nodes[idx as usize].qty = self.nodes[succ as usize].qty;
                self.nodes[idx as usize].owner = self.nodes[succ as usize].owner;
                self.nodes[idx as usize].order_id = self.nodes[succ as usize].order_id;

                self.remove_node(succ)?;
            }
        }

        self.free_node(idx);

        self.header.leaf_count = self.header.leaf_count.saturating_sub(1);

        Ok(())
    }

    /// Helper for remove_node!
    pub fn replace_in_parent(&mut self, idx: u32, new_child: u32) -> Result<()> {
        let parent = self.nodes[idx as usize].parent;

        if parent == NULL {
            self.header.root = new_child;
        } else if idx == self.nodes[parent as usize].left {
            self.nodes[parent as usize].left = new_child;
        } else if idx == self.nodes[parent as usize].right {
            self.nodes[parent as usize].right = new_child;
        }

        if new_child != NULL {
            self.nodes[new_child as usize].parent = parent;
        }

        Ok(())
    }

    /// allocates the free space for a node!
    pub fn allocate_node(&mut self) -> Result<u32> {
        if self.header.free_head != NULL {
            let idx = self.header.free_head;
            self.header.free_head = self.nodes[idx as usize].next;
            self.nodes[idx as usize].next = NULL;
            return Ok(idx);
        }

        let idx = self.header.bump_index;
        if idx as usize >= self.nodes.len() {
            // TODO: fail the position for this particular user!
            return Err(error!(ErrorCode::SlabFull));
        }

        self.header.bump_index += 1;
        return Ok(idx);
    }

    /// Free a node (push back to free list)
    pub fn free_node(&mut self, idx: u32) {
        assert!(idx != NULL, "Can't free null index");

        self.nodes[idx as usize].next = self.header.free_head;
        self.header.free_head = idx;
    }

    /// Get the next node (in-order traversal successor)
    pub fn successor(&self, idx: u32) -> Option<u32> {
        if idx == NULL {
            return None;
        }

        let right = self.nodes[idx as usize].right;

        if right != NULL {
            let mut current = right;
            while self.nodes[current as usize].left != NULL {
                current = self.nodes[current as usize].left;
            }
            return Some(current);
        }

        let mut current = idx;
        let mut parent = self.nodes[current as usize].parent;

        while parent != NULL && current == self.nodes[parent as usize].right {
            current = parent;
            parent = self.nodes[current as usize].parent;
        }

        if parent == NULL {
            return None;
        } else {
            return Some(parent);
        }
    }

    /// Utility: whether this orderbook is empty
    pub fn is_empty(&self) -> bool {
        self.header.root == NULL
    }

    /// Utility: count active nodes
    pub fn active_count(&self) -> u32 {
        self.header.leaf_count
    }

    // Reduce the quantity!
    pub fn reduce_qty(&mut self, idx: u32, filled_qty: u64) -> Result<bool> {
        let node = self.node_mut(idx);

        require!(filled_qty <= node.qty, ErrorCode::InvalidQuantity);

        let original_qty = node.qty;
        let original_margin = node.margin;

        node.qty -= filled_qty;

        if node.qty == 0 {
            self.remove_node(idx)?;
            Ok(true) // Status: Fuck yeah, Success!!!
        } else {
            node.margin = (original_margin as u128)
                .checked_mul(node.qty as u128)
                .ok_or(ErrorCode::InvalidCalculation)?
                .checked_div(original_qty as u128)
                .ok_or(ErrorCode::InvalidCalculation)? as u64;

            Ok(false) // Status: Partially filled :(
        }
    }

    pub fn match_up_to_price(
        &self,
        max_price: u64,
        mut remaining_qty: u64,
    ) -> Result<Vec<(u32, u64, u64, Pubkey)>> {
        let mut fills = Vec::new();
        let mut current_idx = self.best_index();

        while remaining_qty > 0 {
            let idx = match current_idx {
                Some(i) => i,
                None => {
                    break;
                }
            };

            let node = self.node(idx);

            if node.price > max_price {
                break;
            }

            let fill_qty = remaining_qty.min(node.qty);
            fills.push((idx, node.price, fill_qty, node.owner));
            remaining_qty -= fill_qty;

            if fill_qty < node.qty {
                break;
            }

            current_idx = self.successor(idx);
        }

        Ok(fills)
    }

    pub fn clear(&mut self) {
        self.header.leaf_count = 0;
        self.header.free_head = NULL;
        self.header.root = NULL;
        self.header.bump_index = 0;

        for node in self.nodes.iter_mut() {
            *node = SlabNode::default();
        }
    }
}
