/-
  Accounting model of the Lemma vault.

  The conversion functions match `crates/lemma-math/src/lib.rs`.
  Amounts are natural numbers. The on-chain program uses `u64` and
  rejects overflow. This model assumes the same arithmetic succeeds.
-/

namespace Lemma

def virtualAssets : Nat := 1
def virtualShares : Nat := 1000000

def mulDivFloor (a b d : Nat) : Nat :=
  a * b / d

def mulDivCeil (a b d : Nat) : Nat :=
  let prod := a * b
  let q := prod / d
  if prod % d = 0 then q else q + 1

def convertToShares (assets totalAssets totalShares : Nat) : Nat :=
  mulDivFloor assets (totalShares + virtualShares) (totalAssets + virtualAssets)

def convertToAssets (shares totalAssets totalShares : Nat) : Nat :=
  mulDivFloor shares (totalAssets + virtualAssets) (totalShares + virtualShares)

def sharesForAssets (assets totalAssets totalShares : Nat) : Nat :=
  mulDivCeil assets (totalShares + virtualShares) (totalAssets + virtualAssets)

structure Vault where
  assets : Nat
  shares : Nat
  alice : Nat
  bob : Nat
  deriving Repr, DecidableEq

def Vault.shareBound (v : Vault) : Prop :=
  v.shares ≤ v.assets * virtualShares

def Vault.booksBalance (v : Vault) : Prop :=
  v.alice + v.bob = v.shares

def Vault.wf (v : Vault) : Prop :=
  v.shareBound ∧ v.booksBalance

def Vault.claim (v : Vault) (userShares : Nat) : Nat :=
  convertToAssets userShares v.assets v.shares

inductive User where
  | alice
  | bob
  deriving DecidableEq, Repr

def Vault.sharesOf (v : Vault) : User → Nat
  | .alice => v.alice
  | .bob => v.bob

def Vault.credit (v : Vault) : User → Nat → Vault
  | .alice, n => { v with alice := v.alice + n, shares := v.shares + n }
  | .bob, n => { v with bob := v.bob + n, shares := v.shares + n }

def Vault.debit (v : Vault) : User → Nat → Vault
  | .alice, n => { v with alice := v.alice - n, shares := v.shares - n }
  | .bob, n => { v with bob := v.bob - n, shares := v.shares - n }

def deposit (v : Vault) (user : User) (amount : Nat) : Option Vault :=
  if amount = 0 ∨ convertToShares amount v.assets v.shares = 0 then
    none
  else
    some
      { v.credit user (convertToShares amount v.assets v.shares) with
        assets := v.assets + amount }

def redeem (v : Vault) (user : User) (amount : Nat) : Option (Vault × Nat) :=
  if amount = 0 ∨ amount > v.sharesOf user then
    none
  else if convertToAssets amount v.assets v.shares > v.assets then
    none
  else
    some
      ({ v.debit user amount with
          assets := v.assets - convertToAssets amount v.assets v.shares },
        convertToAssets amount v.assets v.shares)

def withdraw (v : Vault) (user : User) (amount : Nat) : Option (Vault × Nat) :=
  if amount = 0 then
    none
  else if sharesForAssets amount v.assets v.shares = 0 ∨
      sharesForAssets amount v.assets v.shares > v.sharesOf user then
    none
  else
    redeem v user (sharesForAssets amount v.assets v.shares)

def harvest (v : Vault) (amount : Nat) : Option Vault :=
  if amount = 0 then none else some { v with assets := v.assets + amount }

def empty : Vault :=
  { assets := 0, shares := 0, alice := 0, bob := 0 }

end Lemma
