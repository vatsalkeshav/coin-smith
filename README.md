# Coin Smith

A safe Bitcoin transaction builder that picks coins, builds a transaction, and explains the result.

It outputs a **PSBT (Partially Signed Bitcoin Transaction)** and shows exactly **how and why** the transaction was constructed.

---

## What it does

Given a wallet snapshot (UTXOs + payments), it:

- selects the best inputs (coins)
- calculates fee + change safely
- builds an unsigned transaction
- exports a **PSBT (BIP-174)**
- generates a clear JSON report  
- and visualizes everything in a simple web UI  

see `./demo.md` for a demo

---

## Quick start

### CLI

Run `./setup.sh` to set things up

```bash
./cli.sh <fixture.json>
```

- writes output to `out/<fixture>.json`

---

### Web UI

```bash
./web.sh
```

- opens a visual transaction builder (default: http://127.0.0.1:3000)
- load a fixture and see how the transaction is built

---

## What you will see

### Core insights
- which coins were selected (and why)
- who gets paid
- where the change goes
- how fees are calculated

### Safety signals
- dust detection
- send-all behavior (no change)
- RBF (replace-by-fee) enabled or not
- locktime (when a tx becomes valid)

---

## Example output

```json
{
  "selected_inputs": 2,
  "outputs": 2,
  "fee_sats": 700,
  "fee_rate_sat_vb": 5.0,
  "rbf_signaling": true,
  "locktime": 850000
}
```

---

## Design philosophy

- **Wallet-safe first** -> never create dust or invalid txs  
- **Protocol-driven** -> built directly on Bitcoin rules  

---

## Notes

- PSBT includes all required prevout data for signing  
- this project was a part of 2026 Summer of Bitcoin Challenge round  

---

## License

MIT License - free to use, modify, and share.

---