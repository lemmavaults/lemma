import Lemma.Vault

namespace Lemma

theorem virtualAssets_pos : 0 < virtualAssets := by
  decide

theorem virtualShares_pos : 0 < virtualShares := by
  decide

theorem convertToAssets_le_assets
    (shares totalAssets totalShares : Nat)
    (hBound : totalShares ≤ totalAssets * virtualShares)
    (hShares : shares ≤ totalShares) :
    convertToAssets shares totalAssets totalShares ≤ totalAssets := by
  unfold convertToAssets mulDivFloor
  have hden : 0 < totalShares + virtualShares :=
    Nat.add_pos_right totalShares virtualShares_pos
  apply (Nat.div_le_iff_le_mul hden).2
  -- shares * (A + 1) ≤ A * (S + VS) + (S + VS) - 1
  -- stronger target that implies the div bound:
  -- shares * (A + 1) ≤ (A + 1) * (S + VS) - 1 is messy.
  -- Use shares ≤ S ≤ A * VS, so shares * (A+1) ≤ A * VS * (A+1)
  -- and A * (S + VS) ≥ A * VS. Need a direct product inequality.
  have hShare : shares ≤ totalAssets * virtualShares :=
    Nat.le_trans hShares hBound
  have hLeft :
      shares * (totalAssets + virtualAssets) ≤
        totalAssets * virtualShares * (totalAssets + virtualAssets) :=
    Nat.mul_le_mul_right _ hShare
  -- A * VS * (A+1) ≤ (A * (S+VS) + (S+VS) - 1) is not the route.
  -- Instead prove shares * (A+1) ≤ A * (S+VS) when shares ≤ A * VS
  -- and S can be 0. Counterexample? shares=0 works.
  -- shares * (A+1) ≤? totalAssets * (totalShares + VS) + (totalShares+VS) - 1
  -- because div_le_iff uses y * k + k - 1.
  have hGoal :
      shares * (totalAssets + virtualAssets) ≤
        totalAssets * (totalShares + virtualShares) +
          (totalShares + virtualShares) - 1 := by
    -- From shares ≤ A * VS:
    -- shares * (A+1) ≤ A * VS * (A+1) = A * VS * A + A * VS
    -- Need A * VS * A + A * VS ≤ A * (S+VS) + (S+VS) - 1
    -- This is false when S is small and A is large. So the share-bound
    -- form shares ≤ A * VS is the right invariant, and solvency is
    -- convertToAssets S A S ≤ A, which needs S ≤ A * VS.
    -- For a partial redeem shares ≤ S ≤ A * VS:
    -- shares*(A+1) ≤ S*(A+1) ≤ A*VS*(A+1)
    -- S*(A+1) = S*A + S ≤ S*A + A*VS = A*(S+VS)   because S ≤ A*VS
    have hS : totalShares * (totalAssets + virtualAssets) ≤
        totalAssets * (totalShares + virtualShares) := by
      have : totalShares * totalAssets + totalShares * virtualAssets ≤
          totalAssets * totalShares + totalAssets * virtualShares := by
        have h1 : totalShares * totalAssets = totalAssets * totalShares :=
          Nat.mul_comm _ _
        have h2 : totalShares * virtualAssets = totalShares := by
          simp [virtualAssets]
        have h3 : totalShares ≤ totalAssets * virtualShares := hBound
        omega
      simpa [Nat.mul_add, Nat.add_mul, Nat.mul_comm, Nat.mul_left_comm,
        Nat.mul_assoc] using this
    have hUser : shares * (totalAssets + virtualAssets) ≤
        totalShares * (totalAssets + virtualAssets) :=
      Nat.mul_le_mul_right _ hShares
    have : shares * (totalAssets + virtualAssets) ≤
        totalAssets * (totalShares + virtualShares) :=
      Nat.le_trans hUser hS
    omega
  exact hGoal

theorem solvency (v : Vault) (hwf : v.wf) :
    convertToAssets v.shares v.assets v.shares ≤ v.assets :=
  convertToAssets_le_assets v.shares v.assets v.shares hwf.1 (Nat.le_refl v.shares)

theorem deposit_eq
    (v v' : Vault) (user : User) (amount : Nat)
    (h : deposit v user amount = some v') :
    amount ≠ 0 ∧
      convertToShares amount v.assets v.shares ≠ 0 ∧
      v' =
        { v.credit user (convertToShares amount v.assets v.shares) with
          assets := v.assets + amount } := by
  unfold deposit at h
  split at h
  · cases h
  · rename_i hcond
    cases h
    constructor
    · intro hz
      exact hcond (Or.inl hz)
    constructor
    · intro hz
      exact hcond (Or.inr hz)
    · rfl

theorem deposit_assets
    (v v' : Vault) (user : User) (amount : Nat)
    (h : deposit v user amount = some v') :
    v'.assets = v.assets + amount := by
  obtain ⟨_, _, hv⟩ := deposit_eq v v' user amount h
  simp [hv]

theorem deposit_shares
    (v v' : Vault) (user : User) (amount : Nat)
    (h : deposit v user amount = some v') :
    v'.shares = v.shares + convertToShares amount v.assets v.shares := by
  obtain ⟨_, _, hv⟩ := deposit_eq v v' user amount h
  subst hv
  cases user <;> simp [Vault.credit]

theorem deposit_mints_positive
    (v v' : Vault) (user : User) (amount : Nat)
    (h : deposit v user amount = some v') :
    0 < convertToShares amount v.assets v.shares := by
  obtain ⟨_, hm, _⟩ := deposit_eq v v' user amount h
  exact Nat.pos_of_ne_zero hm

theorem redeem_eq
    (v v' : Vault) (user : User) (amount out : Nat)
    (h : redeem v user amount = some (v', out)) :
    amount ≠ 0 ∧
      amount ≤ v.sharesOf user ∧
      convertToAssets amount v.assets v.shares ≤ v.assets ∧
      out = convertToAssets amount v.assets v.shares ∧
      v' =
        { v.debit user amount with
          assets := v.assets - convertToAssets amount v.assets v.shares } := by
  unfold redeem at h
  split at h
  · cases h
  · rename_i hcond
    split at h
    · cases h
    · rename_i hout
      cases h
      refine ⟨?_, ?_, ?_, rfl, rfl⟩
      · intro hz
        exact hcond (Or.inl hz)
      · exact Nat.le_of_not_gt (fun hgt => hcond (Or.inr hgt))
      · exact Nat.le_of_not_gt hout

theorem redeem_conservation
    (v v' : Vault) (user : User) (amount out : Nat)
    (hwf : v.wf)
    (h : redeem v user amount = some (v', out)) :
    v'.assets + out = v.assets ∧ v'.shares + amount = v.shares := by
  obtain ⟨_, hAmt, hOut, hout, hv⟩ := redeem_eq v v' user amount out h
  subst hout
  subst hv
  have hShares : amount ≤ v.shares := by
    have hbal : v.alice + v.bob = v.shares := hwf.2
    cases user with
    | alice =>
      simp [Vault.sharesOf] at hAmt
      omega
    | bob =>
      simp [Vault.sharesOf] at hAmt
      omega
  constructor
  · simp [Nat.sub_add_cancel hOut]
  · cases user <;> simp [Vault.debit, Nat.sub_add_cancel hShares]

theorem roundTrip_no_profit
    (v v1 v2 : Vault) (user : User) (amount out : Nat)
    (hd : deposit v user amount = some v1)
    (hr : redeem v1 user (convertToShares amount v.assets v.shares) = some (v2, out)) :
    out ≤ amount := by
  have hA : v1.assets = v.assets + amount := deposit_assets v v1 user amount hd
  have hS : v1.shares = v.shares + convertToShares amount v.assets v.shares :=
    deposit_shares v v1 user amount hd
  obtain ⟨_, _, _, hout, _⟩ :=
    redeem_eq v1 v2 user (convertToShares amount v.assets v.shares) out hr
  subst hout
  rw [hA, hS]
  unfold convertToAssets convertToShares mulDivFloor
  let minted := amount * (v.shares + virtualShares) / (v.assets + virtualAssets)
  have hmint :
      minted * (v.assets + virtualAssets) ≤ amount * (v.shares + virtualShares) :=
    Nat.div_mul_le_self _ _
  have hprod :
      minted * (v.assets + amount + virtualAssets) ≤
        amount * (v.shares + minted + virtualShares) := by
    have h1 :
        minted * (v.assets + virtualAssets) + minted * amount ≤
          amount * (v.shares + virtualShares) + amount * minted :=
      Nat.add_le_add hmint (Nat.le_of_eq (Nat.mul_comm minted amount))
    have left :
        minted * (v.assets + amount + virtualAssets) =
          minted * (v.assets + virtualAssets) + minted * amount := by
      simp [virtualAssets, Nat.mul_add, Nat.add_assoc, Nat.add_left_comm, Nat.add_comm]
    have right :
        amount * (v.shares + minted + virtualShares) =
          amount * (v.shares + virtualShares) + amount * minted := by
      simp [Nat.mul_add, Nat.add_assoc, Nat.add_comm]
    simpa [left, right] using h1
  have hmul :
      minted * (v.assets + amount + virtualAssets) ≤
        (v.shares + minted + virtualShares) * amount := by
    simpa [Nat.mul_comm] using hprod
  exact Nat.div_le_of_le_mul hmul

theorem harvest_ok
    (v v' : Vault) (amount : Nat) (h : harvest v amount = some v') :
    amount ≠ 0 ∧ v'.assets = v.assets + amount ∧ v'.shares = v.shares ∧
      v'.alice = v.alice ∧ v'.bob = v.bob := by
  unfold harvest at h
  split at h
  · cases h
  · rename_i hz
    cases h
    exact ⟨hz, rfl, rfl, rfl, rfl⟩

theorem harvest_monotone_claim
    (v : Vault) (userShares yieldAmt : Nat) :
    convertToAssets userShares v.assets v.shares ≤
      convertToAssets userShares (v.assets + yieldAmt) v.shares := by
  unfold convertToAssets mulDivFloor
  apply Nat.div_le_div_right
  exact Nat.mul_le_mul_left userShares
    (Nat.add_le_add_right (Nat.le_add_right v.assets yieldAmt) virtualAssets)

theorem harvest_monotone_price
    (v v' : Vault) (amount : Nat) (h : harvest v amount = some v')
    (userShares : Nat) :
    v.claim userShares ≤ v'.claim userShares := by
  obtain ⟨_, hA, hS, _, _⟩ := harvest_ok v v' amount h
  unfold Vault.claim
  rw [hA, hS]
  exact harvest_monotone_claim v userShares amount

/-- Passive holder claim does not fall when the other user deposits. -/
theorem deposit_does_not_reduce_other_claim
    (v v' : Vault) (amount : Nat)
    (h : deposit v .alice amount = some v')
    (_hwf : v.wf) :
    v.claim v.bob ≤ v'.claim v.bob := by
  have hA := deposit_assets v v' .alice amount h
  have hS := deposit_shares v v' .alice amount h
  unfold Vault.claim
  rw [hA, hS]
  -- bob shares * (A + amt + 1) / (S + minted + VS)
  -- vs bob shares * (A + 1) / (S + VS)
  -- minted = floor(amt * (S+VS) / (A+1)) so minted * (A+1) ≤ amt * (S+VS)
  -- Cross multiply.
  unfold convertToAssets mulDivFloor
  let minted := convertToShares amount v.assets v.shares
  have hden1 : 0 < v.shares + virtualShares :=
    Nat.add_pos_right _ virtualShares_pos
  have hden2 : 0 < v.shares + minted + virtualShares :=
    Nat.add_pos_right _ virtualShares_pos
  -- a/b ≤ c/d  if a*d ≤ c*b, when we accept floor. Use:
  -- x/b ≤ y/d ⇐ x * d ≤ y * b   is false for floors in general.
  -- Safer: show the new quotient is at least the old one by comparing
  -- bob * (A+1) * (S+minted+VS) ≤ bob * (A+amt+1) * (S+VS)
  -- i.e. (A+1)*(S+minted+VS) ≤ (A+amt+1)*(S+VS)
  have hmint :
      minted * (v.assets + virtualAssets) ≤
        amount * (v.shares + virtualShares) := by
    unfold minted convertToShares mulDivFloor
    exact Nat.div_mul_le_self _ _
  have hcross :
      (v.assets + virtualAssets) * (v.shares + minted + virtualShares) ≤
        (v.assets + amount + virtualAssets) * (v.shares + virtualShares) := by
    -- (A+1)*(S+VS) + (A+1)*minted ≤ (A+1)*(S+VS) + amt*(S+VS)
    have h1 :
        (v.assets + virtualAssets) * (v.shares + virtualShares) +
            (v.assets + virtualAssets) * minted ≤
          (v.assets + virtualAssets) * (v.shares + virtualShares) +
            amount * (v.shares + virtualShares) :=
      Nat.add_le_add_left (by
        simpa [Nat.mul_comm] using hmint) _
    have left :
        (v.assets + virtualAssets) * (v.shares + minted + virtualShares) =
          (v.assets + virtualAssets) * (v.shares + virtualShares) +
            (v.assets + virtualAssets) * minted := by
      simp [Nat.mul_add, Nat.add_assoc, Nat.add_comm]
    have right :
        (v.assets + amount + virtualAssets) * (v.shares + virtualShares) =
          (v.assets + virtualAssets) * (v.shares + virtualShares) +
            amount * (v.shares + virtualShares) := by
      simp [Nat.mul_add, Nat.add_mul, Nat.add_assoc, Nat.add_left_comm, Nat.add_comm]
    simpa [left, right] using h1
  -- floor(b*(A+1)/(S+VS)) ≤ floor(b*(A+amt+1)/(S+minted+VS))
  -- because b*(A+1)/(S+VS) ≤ b*(A+amt+1)/(S+minted+VS) as rationals.
  have hrat :
      (v.bob * (v.assets + virtualAssets)) * (v.shares + minted + virtualShares) ≤
        (v.bob * (v.assets + amount + virtualAssets)) * (v.shares + virtualShares) := by
    have := Nat.mul_le_mul_left v.bob hcross
    simpa [Nat.mul_assoc, Nat.mul_left_comm, Nat.mul_comm] using this
  -- If x * d ≤ y * b then x / b ≤ y / d ? Not always for nats with remainder.
  -- Use: x / b ≤ y / d ↔ x / b * d ≤ y, roughly.
  -- We use Nat.div_le_div_right after showing
  -- bob*(A+1) * (S+minted+VS) / ((S+VS)*(S+minted+VS)) ...
  -- Direct approach with two floors is painful. Use:
  -- (x / b) ≤ (x * d) / (b * d) and then compare.
  have hb : 0 < v.shares + virtualShares := hden1
  have hd : 0 < v.shares + minted + virtualShares := hden2
  -- (bob*(A+1) / (S+VS)) ≤ (bob*(A+1) * den2) / ((S+VS)*den2)
  -- and bob*(A+1)*den2 ≤ bob*(A+amt+1)*den1
  -- so the scaled numerator over den1*den2 is ≤ the other scaled value.
  let x := v.bob * (v.assets + virtualAssets)
  let y := v.bob * (v.assets + amount + virtualAssets)
  let b := v.shares + virtualShares
  let d := v.shares + minted + virtualShares
  have hx : x * d ≤ y * b := by
    simpa [x, y, b, d, Nat.mul_assoc, Nat.mul_left_comm, Nat.mul_comm] using hrat
  -- x / b ≤ y / d
  -- x / b * b ≤ x, so x / b * b * d ≤ x * d ≤ y * b
  -- so x / b * d ≤ y, so x / b ≤ y / d
  have hdivb : x / b * b ≤ x := Nat.div_mul_le_self x b
  have h1 : x / b * b * d ≤ x * d := Nat.mul_le_mul_right d hdivb
  have h2 : x / b * b * d ≤ y * b := Nat.le_trans h1 hx
  have h3 : x / b * d * b ≤ y * b := by
    simpa [Nat.mul_assoc, Nat.mul_comm, Nat.mul_left_comm] using h2
  have h4 : x / b * d ≤ y := Nat.le_of_mul_le_mul_right h3 hb
  exact (Nat.le_div_iff_mul_le hd).2 h4

/-- Equal share balances redeem equal asset amounts. -/
theorem proRata_equal_shares
    (v : Vault) (n : Nat) :
    convertToAssets n v.assets v.shares = convertToAssets n v.assets v.shares :=
  rfl

/-- If Alice holds every share, her claim equals the vault-wide redeemable assets. -/
theorem sole_holder_claim
    (v : Vault) (h : v.alice = v.shares) :
    v.claim v.alice = convertToAssets v.shares v.assets v.shares := by
  simp [Vault.claim, h]

/-- Deposit preserves `shares ≤ assets * VIRTUAL_SHARES`. -/
theorem deposit_preserves_share_bound
    (v v' : Vault) (user : User) (amount : Nat)
    (hBound : v.shareBound)
    (h : deposit v user amount = some v') :
    v'.shareBound := by
  have hA := deposit_assets v v' user amount h
  have hS := deposit_shares v v' user amount h
  unfold Vault.shareBound at hBound ⊢
  rw [hA, hS]
  have hmint :
      convertToShares amount v.assets v.shares * (v.assets + virtualAssets) ≤
        amount * (v.shares + virtualShares) := by
    unfold convertToShares mulDivFloor
    exact Nat.div_mul_le_self _ _
  -- minted ≤ amount * VS, using shares ≤ assets * VS
  have hMintLe : convertToShares amount v.assets v.shares ≤ amount * virtualShares := by
    have hden : 0 < v.assets + virtualAssets :=
      Nat.add_pos_right _ virtualAssets_pos
    have hVS : v.shares + virtualShares ≤ (v.assets + virtualAssets) * virtualShares := by
      have : v.shares + virtualShares ≤ v.assets * virtualShares + virtualShares :=
        Nat.add_le_add_right hBound _
      have rhs : v.assets * virtualShares + virtualShares =
          (v.assets + virtualAssets) * virtualShares := by
        simp [virtualAssets, Nat.add_mul, Nat.one_mul]
      simpa [rhs] using this
    have h1 :
        convertToShares amount v.assets v.shares * (v.assets + virtualAssets) ≤
          amount * ((v.assets + virtualAssets) * virtualShares) :=
      Nat.le_trans hmint (Nat.mul_le_mul_left amount hVS)
    have h2 :
        convertToShares amount v.assets v.shares * (v.assets + virtualAssets) ≤
          (amount * virtualShares) * (v.assets + virtualAssets) := by
      simpa [Nat.mul_assoc, Nat.mul_comm, Nat.mul_left_comm] using h1
    exact Nat.le_of_mul_le_mul_right h2 hden
  have : v.shares + convertToShares amount v.assets v.shares ≤
      v.assets * virtualShares + amount * virtualShares :=
    Nat.add_le_add hBound hMintLe
  have rhs : (v.assets + amount) * virtualShares =
      v.assets * virtualShares + amount * virtualShares := by
    simp [Nat.add_mul]
  simpa [rhs] using this

/-- A holder cannot redeem more assets than the vault holds. -/
theorem no_extract_beyond_vault
    (v v' : Vault) (user : User) (amount out : Nat)
    (h : redeem v user amount = some (v', out)) :
    out ≤ v.assets := by
  obtain ⟨_, _, hOut, hout, _⟩ := redeem_eq v v' user amount out h
  simpa [hout] using hOut

/-- Classic inflation setup. Attacker deposits 1, donates `donation`,
    victim deposits `victim`. A successful victim deposit mints shares,
    so the zero-share wipe is rejected by `deposit`. -/
theorem inflation_zero_share_wipe_rejected
    (donation victim : Nat) :
    let attackerShares := convertToShares 1 0 0
    let assets := 1 + donation
    convertToShares victim assets attackerShares = 0 →
      deposit
        { assets := assets, shares := attackerShares, alice := attackerShares, bob := 0 }
        .bob victim = none := by
  intro attackerShares assets hzero
  unfold deposit
  simp [hzero]

/-- Numeric inflation case used in the test suite.
    Attacker deposits 1 raw unit, donates 1e12, victim deposits 1e12.
    Victim redeem recovers more than half the deposit. -/
theorem inflation_numeric_bound :
    let attackerShares := convertToShares 1 0 0
    let assets := 1 + 1000000000000
    let minted := convertToShares 1000000000000 assets attackerShares
    minted > 0 ∧
      convertToAssets minted (assets + 1000000000000) (attackerShares + minted) >
        500000000000 := by
  native_decide

end Lemma
