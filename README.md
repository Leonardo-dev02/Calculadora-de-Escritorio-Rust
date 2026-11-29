# Calculadora de Escritorio
## Descripción del Proyecto
<pre><strong>Calculadora Básica, por el momento...</strong></pre>
Creada con una interfaz hecha desde cero; usando las tecnologías:
- **Rust**
- **SQLite**

El enfoque principal de este proyecto es (Personalmente), aprender a usar una base de datos como **SQLite**, y crear una interfaz gráfica completamente desde cero. *Siendo un Proyecto de Aprendizaje*.
___
## Motivación y Objetivo del Proyecto
Este proyecto parte de una idea muy simple **Crear una calculadora**, pero su simpleza tiene un propósito. Es parte de mi crecimiento como desarrollador, siendo que me propuse a realizarlo de una manera más ambisiosa, que para mi nivel como desarrollador resulta como un reto de aprendizaje. Decidí NO usar un framework existente, dado que crearlo por cuenta propia me hará aprender como funciona realmente por detras las interfaces y me hará crecer como desarrollador.

### ¿Qué busco Aprender en este proyecto?

* **Arquitectura de Software**: Básicamente no solo crear el proyecto a ciegas y esperar a que todo salga bien, sino más bien, tener el enfoque de primero diseñar la arquitectura que tendra, pensar en como se comunicaran cada módulo y componente a nivel lógico de este proyecto; además de, pensar en el **Flujo de Datos** que tendrá, siendo la experiencia del paso a paso que va a experimentar el usuario.
* **Arquitectura Modular**: Pensar en que modulos serán incolucrados y necesarios para el funcionamiento del proyecto; que funcionen independientemente, es decir, que no necesiten saber de la existencia de los demás, únicamente Van a: recibir datos -> Analizarlos -> Devolver una salida. 
* **Analizar Expresiones en Rust**: Implementar un Parser para aplicar jerarquia de operaciones.
* **Persistencia con Base de Datos**: Aprender a usar e implementar una **Base de Datos** en un proyecto.
* **Gráficos a Bajo Nivel**: Aprender cómo usarlos, cómo funcionan e implementarlos pero, sobre todo, como funcionan en Linux dado que es donde estoy trabajando el proyecto.
___
## Funcionalidades Planeadas (Alcance)
- [ ] Evaluación de expresiones matemáticas con jerarquía de operaciones y paréntesis.
- [ ] Manejo de errores matemáticos (como división entre cero o desbordamiento).
- [ ] Interfaz gráfica propia.
- [ ] Historial persistente con SQLite (consulta ordenada y borrado parcial o total).

*Nota: Esos corchetes vacíos indican que aún no está terminado cada función*
___
## Arquitectura y Estructura del Proyecto
```
calculadora/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs      # Punto de entrada y orquestador entre módulos
    ├── calc.rs      # Evaluación de expresiones matemáticas y manejo de errores
    ├── history.rs   # Persistencia y consulta del historial en SQLite
    └── graphics.rs  # Ventana, eventos, dibujo y estado visual de la interfaz
```