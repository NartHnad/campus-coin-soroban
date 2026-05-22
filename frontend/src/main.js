import * as StellarSdk from "@stellar/stellar-sdk";
import { isConnected, getAddress, signTransaction } from "@stellar/freighter-api";
import "./styles.css";

// Replace this after deploying the Soroban contract.
const CONTRACT_ID = "PASTE_YOUR_CONTRACT_ID_HERE";
const RPC_URL = "https://soroban-testnet.stellar.org";
const NETWORK_PASSPHRASE = "Test SDF Network ; September 2015";

const server = new StellarSdk.rpc.Server(RPC_URL);
const contract = new StellarSdk.Contract(CONTRACT_ID);

const $ = (id) => document.getElementById(id);

$("contract-id-label").textContent = CONTRACT_ID;

function setStatus(message, data = null) {
  $("tx-status").textContent = data
    ? `${message}\n\n${JSON.stringify(data, null, 2)}`
    : message;
}

function addressScVal(address) {
  return StellarSdk.nativeToScVal(address, { type: "address" });
}

function i128ScVal(value) {
  return StellarSdk.nativeToScVal(BigInt(value), { type: "i128" });
}

function stringScVal(value) {
  return StellarSdk.nativeToScVal(value, { type: "string" });
}

async function connectWallet() {
  const connected = await isConnected();
  if (!connected) {
    alert("Please install Freighter wallet first.");
    throw new Error("Freighter is not connected");
  }

  const { address } = await getAddress();
  $("wallet-address").textContent = address;
  return address;
}

async function submitContractCall(functionName, args = []) {
  if (!CONTRACT_ID || CONTRACT_ID.includes("PASTE_")) {
    alert("Set your deployed CONTRACT_ID in frontend/src/main.js first.");
    throw new Error("Missing contract ID");
  }

  const walletAddress = await connectWallet();
  const account = await server.getAccount(walletAddress);

  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call(functionName, ...args))
    .setTimeout(30)
    .build();

  setStatus(`Preparing ${functionName} transaction...`);
  const preparedTx = await server.prepareTransaction(tx);

  const { signedTxXdr } = await signTransaction(preparedTx.toXDR(), {
    networkPassphrase: NETWORK_PASSPHRASE,
  });

  const signedTx = StellarSdk.TransactionBuilder.fromXDR(
    signedTxXdr,
    NETWORK_PASSPHRASE
  );

  setStatus(`Sending ${functionName} transaction...`);
  const sendResult = await server.sendTransaction(signedTx);

  setStatus(`${functionName} submitted. Waiting for confirmation...`, sendResult);
  return sendResult;
}

async function readContract(functionName, args = []) {
  const walletAddress = await connectWallet();
  const account = await server.getAccount(walletAddress);

  const tx = new StellarSdk.TransactionBuilder(account, {
    fee: StellarSdk.BASE_FEE,
    networkPassphrase: NETWORK_PASSPHRASE,
  })
    .addOperation(contract.call(functionName, ...args))
    .setTimeout(30)
    .build();

  const simulated = await server.simulateTransaction(tx);
  if (!StellarSdk.rpc.Api.isSimulationSuccess(simulated)) {
    throw new Error("Simulation failed");
  }

  return simulated.result.retval;
}

$("connect-wallet").addEventListener("click", async () => {
  try {
    await connectWallet();
    setStatus("Wallet connected.");
  } catch (error) {
    setStatus(error.message);
  }
});

$("check-balance").addEventListener("click", async () => {
  try {
    const walletAddress = await connectWallet();
    const owner = $("balance-address").value.trim() || walletAddress;
    const retval = await readContract("balance", [addressScVal(owner)]);
    const balance = StellarSdk.scValToNative(retval);
    $("balance-result").textContent = `${balance.toString()} CAMP`;
    setStatus("Balance loaded.");
  } catch (error) {
    setStatus(error.message);
  }
});

$("mint").addEventListener("click", async () => {
  try {
    const to = $("mint-to").value.trim();
    const amount = $("mint-amount").value;
    await submitContractCall("mint", [addressScVal(to), i128ScVal(amount)]);
  } catch (error) {
    setStatus(error.message);
  }
});

$("transfer").addEventListener("click", async () => {
  try {
    const from = await connectWallet();
    const to = $("transfer-to").value.trim();
    const amount = $("transfer-amount").value;
    await submitContractCall("transfer", [
      addressScVal(from),
      addressScVal(to),
      i128ScVal(amount),
    ]);
  } catch (error) {
    setStatus(error.message);
  }
});

$("redeem").addEventListener("click", async () => {
  try {
    const student = await connectWallet();
    const amount = $("redeem-amount").value;
    const reward = $("redeem-reward").value.trim() || "Campus Reward";
    await submitContractCall("redeem", [
      addressScVal(student),
      i128ScVal(amount),
      stringScVal(reward),
    ]);
  } catch (error) {
    setStatus(error.message);
  }
});
