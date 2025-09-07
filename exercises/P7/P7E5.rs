// 5. Dada una matriz M[MX][MY] que representa el valor de cada píxel de un rectángulo de MX x MY, y asumiendo que todo el rectángulo tiene el mismo color C, excepto una curva cerrada de color C1, se desea hacer una función que, partiendo de un punto interior a la curva cerrada, pueda pintar todo el interior con el color C1.
//Se solicita implementar la función:
// void FloodFill(int M[MX][MY], int X, int Y, int C1);
// Que recibe la matriz de píxeles M, (MX x MY elementos), las coordenadas de un punto (X,Y) interior a la curva cerrada, y el color del contorno C1 (con el cual deberá llenar su interior).
const MX: usize = 6;
const MY: usize = 6;

fn flood_fill(m: &mut [[i32; MY]; MX], x: usize, y: usize, c1: i32) {
    // Verificar límites
    if m[x][y] == c1 {
        return;
    }
    // Pintar el píxel actual
    m[x][y] = c1;
    // Llamadas recursivas en las cuatro direcciones
    if x > 0 {
        flood_fill(m, x - 1, y, c1); // Izquierda
    }
    if x < MX - 1 {
        flood_fill(m, x + 1, y, c1); // Derecha
    }
    if y > 0 {
        flood_fill(m, x, y - 1, c1); // Arriba
    }
    if y < MY - 1 {
        flood_fill(m, x, y + 1, c1); // Abajo
    }
}

fn main() {
}

// To run the function, use `cargo test --bin P7E5`
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flood_fill_small() {
        let mut m = [
            [0, 0, 1, 1, 0, 0],
            [0, 1, 0, 0, 1, 0],
            [1, 1, 0, 0, 0, 1],
            [0, 0, 1, 0, 0, 1],
            [0, 0, 1, 1, 0, 1],
            [0, 0, 0, 0, 1, 0],
        ];
        flood_fill(&mut m, 3, 3, 1);

        let expected = [
            [0, 0, 1, 1, 0, 0],
            [0, 1, 1, 1, 1, 0],
            [1, 1, 1, 1, 1, 1],
            [0, 0, 1, 1, 1, 1],
            [0, 0, 1, 1, 1, 1],
            [0, 0, 0, 0, 1, 0],
        ];

        assert_eq!(m, expected);
    }
}
