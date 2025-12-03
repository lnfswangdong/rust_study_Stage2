// fn main() {
//     println!("Hello, world!");
// }

// // Exercise 1: LAMPORTS as u64, the smallest unit of SOL
// // key points: u64, constant, integer conversion, and why on-chain code never uses f32/f64

// const LAMPORTS_PER_SOL: u64 = 1_000_000_000;
// fn lamports_to_sol_string(lamports: u64) -> String {
//     let whole = lamports / LAMPORTS_PER_SOL;
//     let frac = lamports % LAMPORTS_PER_SOL;
//     format!("{whole}.{:09}", frac)
//     // return format!("{whole}.{:09}", frac);
// }

// fn main() {
//     let fee: u64 = 5_000;
//     let rent: u64 = 2_039_280;
//     println!("fee = {}", lamports_to_sol_string(fee));
//     println!("rent = {}", lamports_to_sol_string(rent));
// }

// // Exercise 2: PublicKey as a fixed-size 32-byte array [u8; 32]
// // Key points: arrays, u8, comparison and printing in hex format

// fn to_hex(bytes: &[u8]) -> String {
//     const HEX: &[u8; 16] = b"0123456789abcdef";
//     let mut s = String::with_capacity(bytes.len() * 2);
//     for &b in bytes {
//         s.push(HEX[(b >> 4) as usize] as char);
//         s.push(HEX[(b & 0x0f) as usize] as char);
//     }
//     return s
// }

// fn main() {
//     let program_id: [u8; 32] = [1u8; 32];
//     let user: [u8; 32] = [2u8; 32];
//     println!("program_id(hex) = {}", to_hex(&program_id));
//     println!("user(hex) = {}", to_hex(&user));
//     println!("same? {}", program_id == user);
//     let bytes_example = [0x12, 0xAB, 0xFF];
//     println!("bytes_example is {}", to_hex(&bytes_example))
// }

// // Exercise 3: (little) Endian format: writing or reading a u64 into/from bytes (common in solana instructions and account data)

// fn main() {
//     let amount: u64 = 42_000;

//     let bytes = amount.to_le_bytes();
//     println!("amount bytes (LE) = {:?}", bytes);
//     let decoded = u64::from_le_bytes(bytes);
//     println!("decode = {}", decoded);
// }

// // Exercise 4: Overflow & Safe Arithmetic: using u128 as an intermediate + checker operations
// // Key points: u64 / u128, multiplication overflow, checked_mul, checked_add

// fn safe_mul_u64(a: u64, b: u64) -> Option<u64> {
//     let prod = (a as u128) * (b as u128);
//     if prod > (u64::MAX as u128) {
//         None
//     } else {
//       Some(prod as u64)  
//     }
// }

// fn main(){
//     let price_per_token: u64 = 9_000_000_000;
//     let qty: u64 = 3;
//     println!("safe mul = {:?}", safe_mul_u64(price_per_token, qty));
//     let max_u64: u64 = u64::MAX;
//     let b_var: u64 = 3; 
//     println!("safe mul = {:?}", safe_mul_u64(max_u64, b_var));
//     println!("checked_add = {:?}", max_u64.checked_add(1));
// }

// // Lesson 5: boolean and u8 bit flags: account permissions / state (bit flags)
// // key points: bool, bitwise operations, using u8 as a flag (common on-chain)

// const FLAG_FROZEN: u8 = 1 << 0;  
// const FLAG_ADMIN: u8 = 1 << 1;

// fn main() {
//     let mut flags: u8 = 0;

//     // set
//     flags |= FLAG_ADMIN;
    
//     // check
//     let is_admin: bool = (flags & FLAG_ADMIN) != 0;
//     println!("is_admin {}", is_admin);
    
//     // toggle
//     flags ^= FLAG_FROZEN;
//     println!("flags = {:#010b}", flags);
    
//     // clear
//     flags &= !FLAG_ADMIN;
//     println!("flags = {:#010b}", flags);
// }

// // Lesson 6: char/UTF-8: instruction "tag" should NOT use char, use u8 instead
// // key points: char is a unicode scalr value (4 bytes), on-chain protocols typically use a u8 tag instead.

// fn main() {
//     let tag_u8: u8 = 1;
//     let tag_char: char = '1';

//     println!{"tag_u8 = {}", tag_u8};
//     println!{"tag_char = {}", tag_char};
//     println!{"size_of<u8> = {} bytes", std::mem::size_of::<u8>()};
//     println!{"size_of<char> = {} bytes", std::mem::size_of::<char>()};
// }

// // Lesson 7: instruction data parsing: [tag: u8 | amount: u64(le)]
// // key points: slices (&[u8]), index ranges, fixed-size arrays, protocol parsing (Solana instruction data)

// fn parse_instruction(data: &[u8]) -> Option<(u8, u64)> {
//     if data.len() != 1+ 8 {
//         return None;
//     }
//     let tag = data[0];
//     let mut amt_bytes = [0u8; 8];
//     amt_bytes.copy_from_slice(&data[1..9]);
//     let amount = u64::from_le_bytes(amt_bytes);
//     Some((tag, amount))
// }

// fn main() {
//     let tag: u8 = 2;
//     let amount: u64 = 123_456;
//     let mut data = Vec::new();
//     data.push(tag);
//     data.extend_from_slice(&amount.to_le_bytes());
//     println!("raw data = {:?}", data);
//     println!("parsed   = {:?}", parse_instruction(&data));
// }

// // Lesson 8) Account data layout: writing/reading fields at fiexed offsets inside a Vec<u8> (state accounts)

// // Key points: u32/u64/bool, offsets, writing and reading bytes, fixed-length fields (e.g., Pubkey = 32 bytes)

// const OFF_VERSION: usize = 0;  // u32 -- 4 bytes
// const OFF_INIT: usize = 4;     // u8 -- 1 bytes
// const OFF_BALANCE: usize = 5;  // u64 -- 8 bytes 
// const OFF_OWNER: usize = 13;   // [u8; 32] -- 32 bytes
// const DATA_LEN: usize = 45;    

// fn main() {
//     // writing

//     let mut data = vec![0u8; DATA_LEN];
//     let version: u32 = 1;
//     data[OFF_VERSION..OFF_VERSION + 4].copy_from_slice(&version.to_le_bytes());

//     let is_initialized: bool = true;
//     data[OFF_INIT] = is_initialized as u8;

//     let balance: u64 = 9_999;
//     data[OFF_BALANCE..OFF_BALANCE + 8].copy_from_slice(&balance.to_le_bytes());
    
//     let owner: [u8; 32] = [7u8; 32];
//     data[OFF_OWNER..OFF_OWNER + 32].copy_from_slice(&owner);
    
//     // reading
//     let mut vbytes = [0u8; 4];
//     vbytes.copy_from_slice(&data[OFF_VERSION..OFF_VERSION + 4]);
//     let v = u32::from_le_bytes(vbytes);

//     let init = data[OFF_INIT] != 0;

//     let mut bbytes = [0u8; 8];
//     bbytes.copy_from_slice(&data[OFF_BALANCE..OFF_BALANCE + 8]);
//     let bal = u64::from_le_bytes(bbytes);

//     let mut obytes = [0u8; 32];
//     obytes.copy_from_slice(&data[OFF_OWNER..OFF_OWNER + 32]);

//     println!("version={}, init={}, balance={}, owner_first_byte={}", v, init, bal, obytes[0]);

// }

// //  Lesson 9: use {..} as block

// fn main () {
//     let lamports: u64 = 1_500_000;
//     let min_balance: u64 = {
//         let base: u64 = 890_880;
//         let extra: u64 = 32_000;
//         base + extra
//     };
    
//     let ok: bool = lamports >= min_balance;
//     println!("lamports = {}, min_balance = {}, ok = {}", lamports, min_balance, ok);
// }

// Lesson 10: Functions + unit type(): Simulate a "transfer" logic (basic types + mutation)
// key points: functions parameters, &mut (mutable references), returning the unit type (), 
// updating u64 values (similar to client-side and on-chain transfer logic)

fn transfer(from: &mut u64, to: &mut u64, amount: u64) -> bool {
    if *from < amount {
        return false;
    }
    *from -= amount;
    *to += amount;
    true
}

fn main() {
    let mut alice: u64 = 10_000;
    let mut bob: u64 = 500;

    let ok = transfer(&mut alice, &mut bob, 3_000);
    println!("ok = {}", ok);
    println!("alice = {}, bob = {}", alice, bob);

    let unit: () = println!("this returns unit");
    let _ = unit;
}