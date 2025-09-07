/* 
2. El algoritmo de Euclides permite calcular el máximo común divisor entre 2 números en forma muy eficiente. Se basa en que si tenemos 2 números enteros A y B, con A >= B, el MCD entre A y B es equivalente al MCD entre B y el resto de la división entera entre A y B ( MCD(A, B) == MCD(B, A%B) ). (Hint: el MCD entre cualquier número X y cero es X). Una relación muy sencilla entre el MCD y el MCM es: MCM(a, b) = (a . b) / MCD(a, b) Realizar funciones que realicen el cálculo del MCD y del MCM de dos números.
*/
fn mcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        mcd(b, a % b)
    }
}

fn mcm(a: u32, b: u32) -> u32 {
    a * b / mcd(a, b)
}

fn main() {
}

// To run the function, use `cargo test --bin P7E2`
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mcd() {
        assert_eq!(mcd(48, 18), 6);
        assert_eq!(mcd(56, 98), 14);
        assert_eq!(mcd(101, 10), 1);
        assert_eq!(mcd(0, 5), 5);
        assert_eq!(mcd(5, 0), 5);
    }

    #[test]
    fn test_mcm() {
        assert_eq!(mcm(4, 5), 20);
        assert_eq!(mcm(6, 8), 24);
        assert_eq!(mcm(21, 6), 42);
        assert_eq!(mcm(0, 5), 0);
        assert_eq!(mcm(5, 0), 0);
    }
}
