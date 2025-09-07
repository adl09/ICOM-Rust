/*
3. Se desea averiguar de cuántas formas posibles se puede llenar un rectángulo de 2xn casilleros utilizando fichas de dominó (de 2x1). En la figura se ve que para n = 1 hay una sola forma, para n = 2 hay 2 formas, para n = 3 hay 3 formas y para n = 4 hay 5 formas. Escribir un programa que calcule la cantidad de formas de llenar con dominós un rectángulo de 2xn casilleros. Hint: Descomponga el problema en combinaciones que empiecen con una ficha vertical y combinaciones que empiecen con fichas horizontales.
*/

fn casilleros(n: u32) -> u32 {
    // El resultado recursivo se basa en la suma de los dos valores anteriores, similar a la secuencia de Fibonacci pero con diferentes valores iniciales. 
    if n == 1 {
        1
    } else if n == 2 {
        2
    } else {
        casilleros(n - 1) + casilleros(n - 2)
    }
}

fn main() {
}

// To run the function, use `cargo test --bin P7E3`
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_casilleros() {
        assert_eq!(casilleros(1), 1);
        assert_eq!(casilleros(2), 2);
        assert_eq!(casilleros(3), 3);
        assert_eq!(casilleros(4), 5);
        assert_eq!(casilleros(5), 8);
        assert_eq!(casilleros(6), 13);
        assert_eq!(casilleros(7), 21);
    }
}
