use std::fs::{File};
use std::io::{Read, Write};

static SIZE_BUFFER: usize = 128;

pub fn zip_file(from: String, to: String) -> Result<(), String> {
    let mut file_from = match File::open(from.clone()) {
        Ok(f) => f,
        Err(e) => return Err(format!("{} - {}", from.clone(), e.to_string()))
    };
    let mut file_to = match File::create(to.clone()) {
        Ok(f) => f,
        Err(e) => return Err(format!("{} - {}", to.clone(), e.to_string()))
    };
    let mut buffer = [0; i8::MAX as usize];
    loop {
        let bytes_read = match file_from.read(&mut buffer) {
            Ok(b) => b,
            Err(e) => return Err(format!("{} - {}", from.clone(), e.to_string()))
        };
        if bytes_read == 0 {
            break;
        }
        let read = &buffer[0..bytes_read];
        let mut it = read.iter();
        loop {
            let mut prev_byte = match it.next() {
                Some(b) => *b,
                None => break,
            };
            let mut v = Vec::with_capacity(i8::MAX as usize + 1);
            v.push(0_u8);
            v.push(prev_byte);
            loop {
                let prev_it = it.clone();
                let byte = match it.next() {
                    Some(&b) => b,
                    None => break,
                };
                let mut count = v[0] as i8;
                if byte == prev_byte {
                    if count >= 0 {
                        let (c, overflow) = count.overflowing_add(2);
                        if overflow {
                            v[0] = (count + 1) as u8;
                            it = prev_it;
                            break;
                        }
                        count = c - 1;
                    } else {
                        it = prev_it;
                        break;
                    }
                } else {
                    if count > 0 {
                        it = prev_it;
                        break;
                    }
                    let (cc, overflow) = count.overflowing_sub(2);
                    if overflow {
                        v[0] = (count - 1) as u8;
                        it = prev_it;
                        break;
                    }
                    count = cc + 1;
                }
                v[0] = count.clone() as u8;
                if count < 0 {
                    v.push(byte);
                }
                prev_byte = byte;              
            }
            let cnt = v[0] as i8;
            if cnt > 0 {
                v[0] += 1;
            } else {
                v[0] -= 1;
            }
            if let Err(e) = file_to.write(v.as_slice()) {
                return Err(e.to_string());
            }
        }
    }
    Ok(())
}


pub fn unzip_file(from: String, to: String) -> Result<(), String> {
    let mut file_from = match File::open(from.clone()) {
        Ok(f) => f,
        Err(e) => return Err(format!("{} - {}", from.clone(), e.to_string()))
    };
    let mut file_to = match File::create(to.clone()) {
        Ok(f) => f,
        Err(e) => return Err(format!("{} - {}", to.clone(), e.to_string()))
    };
    let mut buffer = [0; SIZE_BUFFER];
    let mut cnt_buf = [0_u8; 1];
    loop {
        let bytes_read = match file_from.read(&mut cnt_buf) {
            Ok(b) => b,
            Err(e) => return Err(format!("{} - {}", from.clone(), e.to_string()))
        };
        if bytes_read == 0 {
            break;
        }
        let cnt = cnt_buf[0] as i8;
        if cnt > 0 {
            let bytes_read = match file_from.read(&mut buffer[0..1]) {
                Ok(b) => b,
                Err(e) => return Err(format!("{} - {}", from.clone(), e.to_string()))
            };
            if bytes_read == 0 {
                break;
            }
            if let Err(e) = file_to.write(vec![buffer[0]; cnt as usize].as_slice()) {
                return Err(format!("{} - {}", to.clone(), e.to_string()));
            }
        } else {
            let cc = cnt.abs() as usize;
            let bytes_read = match file_from.read(&mut buffer[0..cc]) {
                Ok(b) => b,
                Err(e) => return Err(format!("{} - {}", from.clone(), e.to_string()))
            };
            if bytes_read == 0 {
                break;
            }
            if let Err(e) = file_to.write(&buffer[0..cc]) {
                return Err(format!("{} - {}", to.clone(), e.to_string()));
            }
        }
    }
    Ok(())
}