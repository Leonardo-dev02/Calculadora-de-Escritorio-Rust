/*  ENUMS
    - Tipos de operadores: +, -, *, /, (, ).
    - Tipos de errores{
        Division entre cero
        Desbordamiento en variable
        Expresion invalida
        Error desconocido
      }
*/
enum Pieza{
    NumeroEntero(i64),
    NumeroFlotante(f64),
    OperacionSuma,
    OperacionResta,
    OperacionMultiplicacion,
    OperacionDivision,
    ParentesisApertura,
    ParentesisCierre,
    MultiplicacionImplicita,
}

enum Reporte{
    Correcto,
    DivisionEntreCero,
    Desbordamiento,
    ExpresionInvalida,
    Desconocido,
}

enum Salida{
    Entero(i64),
    Flotante(f64),
    Error(Reporte),
}

impl Reporte{
    /*
        Lo que hace el lexer es recibir el toda la cadena de texto
        E irla desglozando en tokens, piezas fundamentaales de la expresion
        asaegurandose de, por ejemplo, si detecta espacios en blanco en la cadena ignorarlos
        y de tener un simbolo extraño o letra que no debe estar ahí regresarlo como un error
        en este caso el error tiene variantes gracias a mi enum y regresara uno de tipo ExpresionInvalida
    */
    fn lexer(entrada: String, tokens: &mut Vec<Token>) -> Reporte{




        //Este return es provisional, planeo con un match evaluar lo que haya sucesido en el parcer
        //Y depende a lo que haya sucesido es o que va a retornar
        return Self::Correcto;
    }
}

struct Token{
    valor: String,
    tipo: Pieza
}

fn espacio_de_trabajo(entrada: String) -> Salida{

    let mut tokens: Vec<Token> = Vec::new();
    let reporte: Reporte;

    reporte = Reporte::lexer(entrada, &mut tokens);

    match reporte {
        Reporte::Correcto => {
            let resultado: Salida = parser(&mut tokens);


            
            return resultado;
        }
        Reporte::DivisionEntreCero => {
            return Salida::Error(Reporte::DivisionEntreCero);
        }
        Reporte::Desbordamiento => {
            return Salida::Error(Reporte::Desbordamiento);
        }
        Reporte::ExpresionInvalida => {
            return Salida::Error(Reporte::ExpresionInvalida);
        }
        _ =>{
            
            return Salida::Error(Reporte::Desconocido);
        }
    }

    
}
/*
    Lo que hace el parser es que una vez ya desglozada la entrada y transformada en aquellas piezas fundamentales/Tokens
    Se va a encargar de acomodar e ir operando la expresion matemática de acuerdo a la jerarquia de operaciones
*/
fn parser(tokens: &mut Vec<Token>) -> Salida{
    let resultado_entero: i64 = 0;
    let resultado_flotante: f64;

    //Este return es provisional ya que pronto implementaré la lógica que definirá si retorna un resultado u otro
    return Salida::Entero(resultado_entero);
}