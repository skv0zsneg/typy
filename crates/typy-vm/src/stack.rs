/// Errors for Stack implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackError {
    /// Return on stack overflow.
    Overflow,
    /// Return on stack underflow.
    Underflow,
}

/// A bounded LIFO stack backed by caller-provided memory.
///
/// The stack does not allocate memory dynamically.
///
/// # Invariants
///
/// - The length never exceeds the buffer capacity.
/// - Active elements occupy the range `0..len`.
/// - Failed operations leave the stack unchanged.
///
/// All stack operations have O(1) time complexity.
pub struct Stack<'a> {
    buffer: &'a mut [i32],
    len: usize,
}

impl<'a> Stack<'a> {
    /// Creates a new stack with the given buffer.
    /// 
    /// Passed buffer implemented as empty regardless of it's content.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::stack::Stack;
    ///
    /// let mut buffer = [0_i32; 4];
    /// let stack = Stack::new(&mut buffer);
    ///
    /// assert_eq!(stack.len(), 0);
    /// assert_eq!(stack.capacity(), 4);
    /// assert!(stack.is_empty());
    /// ```
    ///
    pub fn new(buffer: &'a mut [i32]) -> Self {
        Stack { buffer, len: 0 }
    }

    /// Pushes value to top of stack
    /// 
    /// # Errors
    ///
    /// Returns [`StackError::Overflow`] if the stack is full.
    /// The stack remains unchanged on error.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::stack::Stack;
    ///
    /// let mut buffer = [0_i32; 4];
    /// let mut stack = Stack::new(&mut buffer);
    ///
    /// assert_eq!(stack.push(10), Ok(()));
    /// ```
    ///
    pub fn push(&mut self, value: i32) -> Result<(), StackError> {
        if self.len() >= self.capacity() {
            return Err(StackError::Overflow);
        }
        self.buffer[self.len] = value;
        self.len += 1;
        Ok(())
    }

    /// Pops value from top of stack
    /// 
    /// # Errors
    ///
    /// Returns [`StackError::Underflow`] if the stack is empty.
    /// The stack remains unchanged on error.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::stack::Stack;
    ///
    /// let mut buffer = [0_i32; 4];
    /// let mut stack = Stack::new(&mut buffer);
    ///
    /// assert_eq!(stack.push(10), Ok(()));
    /// assert_eq!(stack.pop(), Ok(10));
    /// ```
    ///
    pub fn pop(&mut self) -> Result<i32, StackError> {
        if self.is_empty() {
            return Err(StackError::Underflow);
        }
        self.len -= 1;
        Ok(self.buffer[self.len])
    }

    /// Returns the number of elements in the stack.
    ///
    /// # Example
    ///
    /// ```
    /// use typy_vm::stack::Stack;
    ///
    /// let mut buffer = [0_i32; 4];
    /// let mut stack = Stack::new(&mut buffer);
    ///
    /// assert_eq!(stack.len(), 0);
    /// ```
    ///
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns the capacity of the stack.
    pub fn capacity(&self) -> usize {
        self.buffer.len()
    }

    /// Check stack for empty
    ///
    /// # Example
    ///
    /// ```
    /// use typy_vm::stack::Stack;
    ///
    /// let mut buffer = [0_i32; 4];
    /// let mut stack = Stack::new(&mut buffer);
    ///
    /// assert!(stack.is_empty());
    /// ```
    ///
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pops_values_in_reverse_order() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.push(10), Ok(()));
        assert_eq!(stack.push(20), Ok(()));
        assert_eq!(stack.push(30), Ok(()));

        assert_eq!(stack.pop(), Ok(30));
        assert_eq!(stack.pop(), Ok(20));
        assert_eq!(stack.pop(), Ok(10));

        assert!(stack.is_empty());
    }

    #[test]
    fn push_increases_length() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.len(), 0);
        assert_eq!(stack.push(10), Ok(()));
        assert_eq!(stack.len(), 1);
        assert_eq!(stack.push(20), Ok(()));
        assert_eq!(stack.len(), 2);
    }

    #[test]
    fn pop_decreases_length() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.push(10), Ok(()));
        assert_eq!(stack.push(20), Ok(()));
        assert_eq!(stack.len(), 2);

        assert_eq!(stack.pop(), Ok(20));
        assert_eq!(stack.len(), 1);
        assert_eq!(stack.pop(), Ok(10));
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn push_on_full_stack_returns_overflow() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.push(10), Ok(()));
        assert_eq!(stack.push(20), Ok(()));
        assert_eq!(stack.push(30), Ok(()));
        assert_eq!(stack.push(40), Ok(()));
        assert_eq!(stack.push(50), Err(StackError::Overflow));
    }

    #[test]
    fn pop_on_empty_stack_returns_underflow() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.pop(), Err(StackError::Underflow));
    }

    #[test]
    fn overflow_preserves_stack_state() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.push(10), Ok(()));
        assert_eq!(stack.push(20), Ok(()));
        assert_eq!(stack.push(30), Ok(()));
        assert_eq!(stack.push(40), Ok(()));
        assert_eq!(stack.push(50), Err(StackError::Overflow));

        assert_eq!(stack.len(), 4);
        assert_eq!(stack.capacity(), 4);
        assert_eq!(stack.pop(), Ok(40));
        assert_eq!(stack.pop(), Ok(30));
        assert_eq!(stack.pop(), Ok(20));
        assert_eq!(stack.pop(), Ok(10));
        assert_eq!(stack.len(), 0);
        assert_eq!(stack.capacity(), 4);
    }

    #[test]
    fn underflow_preserves_stack_state() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.pop(), Err(StackError::Underflow));
        assert_eq!(stack.len(), 0);
        assert_eq!(stack.capacity(), 4);

        assert_eq!(stack.push(42), Ok(()));
        assert_eq!(stack.pop(), Ok(42));
    }

    #[test]
    fn supports_zero_capacity() {
        let mut buffer = [0_i32; 0];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.len(), 0);
        assert_eq!(stack.capacity(), 0);
        assert!(stack.is_empty());

        assert_eq!(stack.push(10), Err(StackError::Overflow));
        assert_eq!(stack.pop(), Err(StackError::Underflow));

        assert!(stack.is_empty());
    }

    #[test]
    fn reuses_slots_after_pop() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.push(10), Ok(()));
        assert_eq!(stack.push(20), Ok(()));
        assert_eq!(stack.pop(), Ok(20));
        assert_eq!(stack.push(30), Ok(()));
        assert_eq!(stack.len(), 2);

        assert_eq!(stack.pop(), Ok(30));
        assert_eq!(stack.pop(), Ok(10));
        assert!(stack.is_empty());
    }

    #[test]
    fn supports_i32_boundary_values() {
        let mut buffer = [0_i32; 4];
        let mut stack = Stack::new(&mut buffer);

        assert_eq!(stack.push(i32::MAX), Ok(()));
        assert_eq!(stack.push(i32::MIN), Ok(()));
        assert_eq!(stack.len(), 2);

        assert_eq!(stack.pop(), Ok(i32::MIN));
        assert_eq!(stack.pop(), Ok(i32::MAX));
        assert!(stack.is_empty());
    }

    #[test]
    fn uses_caller_provided_memory() {
        let mut buffer = [0_i32; 4];

        {
            let mut stack = Stack::new(&mut buffer);

            assert_eq!(stack.push(10), Ok(()));
            assert_eq!(stack.push(20), Ok(()));
        }

        assert_eq!(buffer, [10, 20, 0, 0]);
    }
}
