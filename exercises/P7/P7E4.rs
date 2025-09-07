// 4. Implementar una función que resuelva el problema de las torres de Hanoi de N discos. Encontrar la cantidad de movimientos que hay que resolver el problema en función de N. Suponga que cuenta con una máquina capaz de mover 1 millón de discos por segundo. ¿Qué tiempo le llevaría resolver el problema original de 99 discos?

fn hanoi(n: u32, from: u32, to: u32, aux: u32) {
    if n == 1 {
        println!("Moviendo de {} a {}", from, to);
    } else {
        hanoi(n - 1, from, aux, to);
        hanoi(1, from, to, aux);
        hanoi(n - 1, aux, to, from);
    }
}

fn movimientos_hanoi(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        2 * movimientos_hanoi(n - 1) + 1
    }
}

fn main() {}

// To run the function, use `cargo test --bin P7E4`
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_hanoi() {
        hanoi(3, 1, 3, 2);
    }
    #[test]
    fn test_movimientos_hanoi() {
        assert_eq!(movimientos_hanoi(0), 0);
        assert_eq!(movimientos_hanoi(1), 1);
        assert_eq!(movimientos_hanoi(2), 3);
        assert_eq!(movimientos_hanoi(3), 7);
        assert_eq!(movimientos_hanoi(4), 15);
        assert_eq!(movimientos_hanoi(5), 31);
        assert_eq!(movimientos_hanoi(10), 1023);
    }
}
