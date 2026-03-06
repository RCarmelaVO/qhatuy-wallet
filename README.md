# Qhatuy Wallet

![Solana](https://img.shields.io/badge/Solana-9945FF?style=for-the-badge&logo=solana&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust)
![Anchor](https://img.shields.io/badge/Anchor-3C3C3D?style=for-the-badge)

## Sobre el proyecto

**Qhatuy** significa *“vender”* en lengua **aymara**.

Este proyecto nace de una experiencia personal viviendo en **Yunguyo, Puno (Perú)**, una ciudad ubicada en la frontera con Bolivia.

Durante el año 2022 ocurrió un conflicto social en la región que obligó a cerrar muchas tiendas y mercados. En ese momento, vender o comprar alimentos en Yunguyo se volvió muy difícil.

Para poder sostener a mi familia, tenía que salir alrededor de las **5 de la mañana** y cruzar la frontera hacia Bolivia para vender artesanías de forma ambulante. Con el dinero obtenido compraba productjos básicos como **arroz, aceite, pollo y otros alimentos** para mi familia en Yunguyo.

Durante ese tiempo observé un problema constante:

Cuando las personas cruzan la frontera y cambian dinero entre **soles peruanos y bolivianos**, muchas veces reciben menos dinero del que corresponde debido a comisiones informales o tipos de cambio injustos.

---

# Problema

En zonas fronterizas es común que los pequeños comerciantes tengan que cambiar moneda constantemente.

Sin embargo:

- El tipo de cambio no siempre es transparente.
- Los intermediarios suelen quedarse con una parte del dinero.
- Los vendedores informales tienen pocas herramientas financieras para proteger el valor de su trabajo.

---

# Propuesta

**Qhatuy Wallet** es un backend desarrollado en **Rust** para la blockchain de Solana que permite gestionar **billeteras digitales utilizando Program Derived Addresses (PDA)**.

El objetivo del proyecto es explorar cómo la tecnología blockchain puede ayudar a pequeños comerciantes a:

- gestionar múltiples billeteras digitales
- registrar balances de forma transparente
- reducir intermediarios en operaciones económicas

Aunque este proyecto es un prototipo educativo, busca demostrar cómo herramientas descentralizadas podrían apoyar a vendedores en regiones fronterizas.

---

# Funcionalidades

El programa implementa un sistema **CRUD** para billeteras.

### Create
Crear una nueva billetera.

### Read
Consultar la información de una billetera.

### Update
Actualizar el nombre o balance de la billetera.

### Delete
Eliminar una billetera y cerrar la cuenta.

Cada billetera se crea como una **Program Derived Address (PDA)** usando las siguientes seeds:

["wallet", user, wallet_id]


Esto permite que un mismo usuario tenga **múltiples billeteras**.

---

# Program ID (Devnet)

Deployed program HxYmvprM6E848b1Zjx7GpVpLPuQHu5t7KAuRGG4Gky47


---

# Tecnologías utilizadas

- Rust
- Anchor Framework
- Solana Blockchain

---

# Open in Solana Playground

Puedes abrir el entorno de desarrollo aquí:

[Open Solana Playground](https://beta.solpg.io)

---

## 📂 Project Structure

qhatuy-wallet
│
├── programs
│   └── qhatuy_wallet
│       └── src
│           └── lib.rs
│
├── tests
│
├── Cargo.toml
├── Anchor.toml
└── README.md

---

# Objetivo educativo

Este proyecto fue desarrollado como parte del aprendizaje de desarrollo en **Solana usando Rust y Anchor**.

El enfoque principal es comprender:

- creación de cuentas en Solana
- uso de Program Derived Addresses (PDA)
- implementación de operaciones CRUD en programas on-chain
