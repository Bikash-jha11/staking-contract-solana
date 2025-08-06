import * as anchor from "@coral-xyz/anchor";
import assert from "assert";
import * as web3 from "@solana/web3.js";
import type { StakingContract } from "../target/types/staking_contract";

describe("Test", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.StakingContract as anchor.Program<StakingContract>;
  
  it("initialize", async () => {
     const newAccount = await web3.Keypair.generate();

     const txn = await program.methods.init().accounts({
      stakeAccount: newAccount.publicKey,
      user:program.provider.publicKey,
     }).signers([newAccount]).rpc();

       const account = await program.account.stakeData.fetch(newAccount.publicKey);
       assert.equal(account.stakedAmount,0)
  });

  

});
