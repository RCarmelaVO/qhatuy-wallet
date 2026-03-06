# Qhatuy Wallet

![Solana](https://img.shields.io/badge/Solana-9945FF?style=for-the-badge\&logo=solana\&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge\&logo=rust)
![Anchor](https://img.shields.io/badge/Anchor-3C3C3D?style=for-the-badge)

A simple **Solana smart contract project** built with **Rust and Anchor** that demonstrates how to create and manage **multiple digital wallets using Program Derived Addresses (PDA)**.

---

# 🌎 Story Behind the Project

**Qhatuy** means **“to sell”** in the **Aymara language**.

This project was inspired by a personal experience while living in **Yunguyo, Puno (Peru)**, a small city located on the **border between Peru and Bolivia**.

In **2022**, a social conflict in the region forced many shops and markets to close. At that time, it became very difficult to sell products or even buy food locally.

To support my family, I had to wake up around **5:00 AM** and cross the border into **Bolivia** to sell **handmade crafts as a street vendor**. With the money I earned, I bought basic goods such as:

* rice
* cooking oil
* chicken
* other essential groceries

and brought them back to **Yunguyo** so my family could eat.

During this time, I noticed a recurring issue.

When people cross the border and exchange money between **Peruvian soles and Bolivian bolivianos**, they often receive **less money than expected** due to informal fees or unfair exchange rates.

This experience inspired the idea behind **Qhatuy Wallet**.

---

# ⚠️ Problem

In many border regions, small merchants frequently need to exchange currencies.

However:

* Exchange rates are not always transparent
* Intermediaries often take hidden commissions
* Informal sellers have limited access to financial tools
* Small traders cannot easily protect the value of their work

---

# 💡 Solution Idea

**Qhatuy Wallet** explores how **blockchain technology** could help small merchants manage digital balances more transparently.

This project implements a **backend smart contract on Solana** that allows users to create and manage **multiple wallets using Program Derived Addresses (PDA)**.

The goal is to explore how decentralized systems could help:

* reduce intermediaries
* create transparent records of balances
* support financial tools for border merchants

This is currently an **educational prototype**.

---

# ⚙️ Features

The smart contract implements a **CRUD system** for wallets.

### 🟢 Create

Create a new wallet account.

### 🔍 Read

Retrieve wallet information.

### ✏️ Update

Update wallet name or balance.

### ❌ Delete

Delete a wallet and close the account.

Each wallet is created using **Program Derived Addresses (PDA)** with the following seeds:

```
["wallet", user, wallet_id]
```

This allows a single user to manage **multiple wallets** within the program.

---

# 🧾 Program ID (Devnet)

```
HxYmvprM6E848b1Zjx7GpVpLPuQHu5t7KAuRGG4Gky47
```

---

# 🛠 Technologies Used

* **Rust**
* **Solana Blockchain**
* **Anchor Framework**

---

# 🚀 Open in Solana Playground

You can explore Solana development here:

https://beta.solpg.io

---

# 📂 Project Structure

```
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
```

---

# 🔮 Future Improvements

Possible future improvements for the project:

* add token support (SPL tokens)
* implement secure balance transfers
* integrate with a frontend wallet interface
* explore cross-border payment solutions
* add real exchange rate integrations

---

# 🎓 Educational Purpose

This project was developed as part of learning **Solana smart contract development using Rust and Anchor**.

Key learning topics include:

* Solana account model
* Program Derived Addresses (PDA)
* On-chain program development
* CRUD operations in smart contracts

