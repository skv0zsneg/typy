/// Operation codes supported by TyPy bytecode v0.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    /// Pushes the signed 32-bit integer operand onto the stack.
    ///
    /// # Stack effect
    ///
    /// `[...] -> [..., number]`
    ///
    /// # Encoding
    ///
    /// - Opcode: `0x01`.
    /// - Operand: a signed 32-bit little-endian integer.
    /// - Instruction size: 5 bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::bytecode::Opcode;
    ///
    /// let [a, b, c, d] = 256_i32.to_le_bytes();
    /// let instruction = [Opcode::PushI32 as u8, a, b, c, d];
    ///
    /// assert_eq!(instruction, [0x01, 0x00, 0x01, 0x00, 0x00]);
    ///
    /// let [a, b, c, d] = (-256_i32).to_le_bytes();
    /// let instruction = [Opcode::PushI32 as u8, a, b, c, d];
    ///
    /// assert_eq!(instruction, [0x01, 0x00, 0xFF, 0xFF, 0xFF]);
    /// ```
    PushI32 = 0x01,

    /// Replaces the top two signed 32-bit integers with their sum (`lhs + rhs`).
    ///
    /// # Stack effect
    ///
    /// `[..., lhs, rhs] -> [..., result]`
    ///
    /// # Encoding
    ///
    /// - Opcode: `0x02`.
    /// - Operand: none.
    /// - Instruction size: 1 byte.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::bytecode::Opcode;
    ///
    /// let instruction = [Opcode::AddI32 as u8];
    /// assert_eq!(instruction, [0x02]);
    /// ```
    AddI32 = 0x02,

    /// Replaces the top two signed 32-bit integers with their difference (`lhs - rhs`).
    ///
    /// # Stack effect
    ///
    /// `[..., lhs, rhs] -> [..., result]`
    ///
    /// # Encoding
    ///
    /// - Opcode: `0x03`.
    /// - Operand: none.
    /// - Instruction size: 1 byte.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::bytecode::Opcode;
    ///
    /// let instruction = [Opcode::SubI32 as u8];
    /// assert_eq!(instruction, [0x03]);
    /// ```
    SubI32 = 0x03,

    /// Replaces the top two signed 32-bit integers with their product (`lhs * rhs`).
    ///
    /// # Stack effect
    ///
    /// `[..., lhs, rhs] -> [..., result]`
    ///
    /// # Encoding
    ///
    /// - Opcode: `0x04`.
    /// - Operand: none.
    /// - Instruction size: 1 byte.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::bytecode::Opcode;
    ///
    /// let instruction = [Opcode::MulI32 as u8];
    /// assert_eq!(instruction, [0x04]);
    /// ```
    MulI32 = 0x04,

    /// Stops execution without changing the stack.
    ///
    /// # Stack effect
    ///
    /// `[...] -> [...]`
    ///
    /// # Encoding
    ///
    /// - Opcode: `0xFF`.
    /// - Operand: none.
    /// - Instruction size: 1 byte.
    ///
    /// # Examples
    ///
    /// ```
    /// use typy_vm::bytecode::Opcode;
    ///
    /// let instruction = [Opcode::Halt as u8];
    /// assert_eq!(instruction, [0xFF]);
    /// ```
    Halt = 0xFF,
}
