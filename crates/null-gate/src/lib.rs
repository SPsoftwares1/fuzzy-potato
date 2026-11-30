use core::fmt;
pub const HEADER_LEN: usize = 4;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum DecodeError { TruncatedHeader, LengthOverflow, PayloadTooLarge{declared:usize,maximum:usize}, TruncatedPayload{declared:usize,available:usize} }
impl fmt::Display for DecodeError { fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result { match self { Self::TruncatedHeader=>write!(f,"truncated header"),Self::LengthOverflow=>write!(f,"length overflow"),Self::PayloadTooLarge{declared,maximum}=>write!(f,"payload {declared} exceeds maximum {maximum}"),Self::TruncatedPayload{declared,available}=>write!(f,"truncated payload: {declared} declared, {available} available") } } }
impl std::error::Error for DecodeError {}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Frame<'a>{payload:&'a [u8]}
impl<'a> Frame<'a>{
 pub const fn new(payload:&'a [u8])->Self{Self{payload}}
 pub const fn payload(self)->&'a [u8]{self.payload}
 pub const fn len(self)->usize{self.payload.len()}
 pub const fn is_empty(self)->bool{self.payload.is_empty()}
 pub fn encode(self,out:&mut Vec<u8>)->Result<(),DecodeError>{let n=u32::try_from(self.payload.len()).map_err(|_|DecodeError::LengthOverflow)?;out.extend_from_slice(&n.to_be_bytes());out.extend_from_slice(self.payload);Ok(())}
}
pub fn decode(input:&[u8],maximum:usize)->Result<(Frame<'_>,usize),DecodeError>{
 if input.len()<HEADER_LEN{return Err(DecodeError::TruncatedHeader)}
 let n=usize::try_from(u32::from_be_bytes([input[0],input[1],input[2],input[3]])).map_err(|_|DecodeError::LengthOverflow)?;
 if n>maximum{return Err(DecodeError::PayloadTooLarge{declared:n,maximum})}
 let available=input.len()-HEADER_LEN;if available<n{return Err(DecodeError::TruncatedPayload{declared:n,available})}
 let end=HEADER_LEN.checked_add(n).ok_or(DecodeError::LengthOverflow)?;Ok((Frame::new(&input[HEADER_LEN..end]),end))
}
#[cfg(test)] mod tests{
 use super::*;
 #[test]fn null_and_binary_roundtrip(){let p=[0,255,65,0,128];let mut w=Vec::new();Frame::new(&p).encode(&mut w).unwrap();let(f,n)=decode(&w,20).unwrap();assert_eq!(f.payload(),p);assert_eq!(n,w.len());}
 #[test]fn empty(){let mut w=Vec::new();Frame::new(&[]).encode(&mut w).unwrap();assert_eq!(w,[0,0,0,0]);let(f,n)=decode(&w,0).unwrap();assert!(f.is_empty());assert_eq!(n,4);}
 #[test]fn concatenated(){let mut w=Vec::new();Frame::new(b"one").encode(&mut w).unwrap();Frame::new(&[b't',b'w',b'o',0]).encode(&mut w).unwrap();let(a,n)=decode(&w,8).unwrap();let(b,m)=decode(&w[n..],8).unwrap();assert_eq!(a.payload(),b"one");assert_eq!(b.payload(),[b't',b'w',b'o',0]);assert_eq!(n+m,w.len());}
 #[test]fn short_header(){assert_eq!(decode(&[0,1],10),Err(DecodeError::TruncatedHeader));}
 #[test]fn short_payload(){assert_eq!(decode(&[0,0,0,3,0],10),Err(DecodeError::TruncatedPayload{declared:3,available:1}));}
 #[test]fn size_limit(){assert_eq!(decode(&[0,0,0,5],4),Err(DecodeError::PayloadTooLarge{declared:5,maximum:4}));}
}