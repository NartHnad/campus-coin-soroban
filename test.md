## 1. Check Balance

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- balance --owner GADDO4TFECOIFVIPNRMAQCIPURMQY66RHIRRHPEVBONP2UGTRBUS7JHQ
```

Expected result:

```text
1000
```

## 2. Check Total Supply

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- total_supply
```

Expected result:

```text
1000
```

## 3. Mint More Tokens

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- mint --to GADDO4TFECOIFVIPNRMAQCIPURMQY66RHIRRHPEVBONP2UGTRBUS7JHQ --amount 500
```

After minting, check balance again. Expected result:

```text
1500
```

## 4. Create a Second Test Wallet

```cmd
stellar keys generate student2 --network testnet --fund
stellar keys address student2
```

Copy the returned `G...` address and use it in transfer tests.

## 5. Transfer Tokens

Replace `STUDENT2_PUBLIC_KEY` with the address from the previous step.

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- transfer --from GADDO4TFECOIFVIPNRMAQCIPURMQY66RHIRRHPEVBONP2UGTRBUS7JHQ --to STUDENT2_PUBLIC_KEY --amount 200
```

Check balance of student2:

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- balance --owner STUDENT2_PUBLIC_KEY
```

Expected result:

```text
200
```

## 6. Redeem Tokens

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- redeem --from GADDO4TFECOIFVIPNRMAQCIPURMQY66RHIRRHPEVBONP2UGTRBUS7JHQ --amount 100 --reason "Redeem campus voucher"
```

After redeeming, check balance and total supply again.

## 7. Negative Test: Invalid Mint Amount

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- mint --to GADDO4TFECOIFVIPNRMAQCIPURMQY66RHIRRHPEVBONP2UGTRBUS7JHQ --amount 0
```

Expected result: transaction should fail with invalid amount error.

## 8. Negative Test: Transfer More Than Balance

Replace `STUDENT2_PUBLIC_KEY` with a real test wallet address.

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- transfer --from GADDO4TFECOIFVIPNRMAQCIPURMQY66RHIRRHPEVBONP2UGTRBUS7JHQ --to STUDENT2_PUBLIC_KEY --amount 999999999
```

Expected result: transaction should fail with insufficient balance error.

## Useful Links

- Mint transaction: https://stellar.expert/explorer/testnet/tx/5ec5c6b6d1e15c27bb188ed562a1d44da58d1621eb664b156ab5638f48969946
- Stellar Testnet Explorer: https://stellar.expert/explorer/testnet

## Notes

- Always use Testnet for testing.
- Never commit private keys or secret keys to GitHub.
- If an argument name does not work, run the function help command:

```cmd
stellar contract invoke --id CBQSMFY5IXCRFSB4PKZVO3LAHMJMVMQKFOVNCNDQPKOT4NQPUAHZCOXE --source-account student --network testnet -- FUNCTION_NAME --help
```