import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PerpDex } from "../target/types/perp_dex";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import { 
  TOKEN_PROGRAM_ID, 
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddressSync,
  createMint,
  getAccount
} from "@solana/spl-token";
import { assert } from "chai";

describe("perp-dex", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.PerpDex as Program<PerpDex>;
  const admin = provider.wallet as anchor.Wallet;

  let usdcMint: PublicKey;

  before(async () => {
    usdcMint = await createMint(
      provider.connection,
      admin.payer,
      admin.publicKey,
      null,
      6
    );

    console.log("USDC Mint created:", usdcMint.toBase58());
  });

  describe("Initialize Global Config", () => {
    const testParams = {
      tradingPaused: false,
      takerFeeBps: 10,
      makerRebateBps: 5, 
      liqPenaltyBps: 500,
      oracleBandBps: 100,
      fundingIntervalSecs: 3600,
    };

    it("Should initialize global config with correct parameters", async () => {
      const [globalConfig] = PublicKey.findProgramAddressSync(
        [Buffer.from("global-config")],
        program.programId
      );

      const [requestQueue] = PublicKey.findProgramAddressSync(
        [Buffer.from("request-queue")],
        program.programId
      );

      const [eventQueue] = PublicKey.findProgramAddressSync(
        [Buffer.from("event-queue")],
        program.programId
      );

      const marginPool = getAssociatedTokenAddressSync(
        usdcMint,
        globalConfig,
        true
      );

      const insuranceFund = getAssociatedTokenAddressSync(
        usdcMint,
        globalConfig,
        true
      );

      const feeVault = getAssociatedTokenAddressSync(
        usdcMint,
        globalConfig,
        true
      );

      const tx = await program.methods
        .initializeGlobalConfig(
          testParams.tradingPaused,
          testParams.takerFeeBps,
          testParams.makerRebateBps,
          testParams.liqPenaltyBps,
          testParams.oracleBandBps,
          testParams.fundingIntervalSecs
        )
        .accounts({
          admin: admin.publicKey,
          tokenMint: usdcMint,
          marginPool,
          insuranceFund,
          feeVault,
          globalConfig,
          requestQueue,
          eventQueue,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .rpc();

      console.log("Initialize transaction signature:", tx);

      const globalConfigAccount = await program.account.globalConfig.fetch(
        globalConfig
      );

      assert.equal(
        globalConfigAccount.authority.toBase58(),
        admin.publicKey.toBase58(),
        "Authority should match admin"
      );

      assert.equal(
        globalConfigAccount.tradingPaused,
        testParams.tradingPaused,
        "Trading paused flag should match"
      );

      assert.equal(
        globalConfigAccount.takerFeeBps,
        testParams.takerFeeBps,
        "Taker fee bps should match"
      );

      assert.equal(
        globalConfigAccount.makerRebateBps,
        testParams.makerRebateBps,
        "Maker rebate bps should match"
      );

      assert.equal(
        globalConfigAccount.liqPenaltyBps,
        testParams.liqPenaltyBps,
        "Liquidation penalty bps should match"
      );

      assert.equal(
        globalConfigAccount.oracleBandBps,
        testParams.oracleBandBps,
        "Oracle band bps should match"
      );

      assert.equal(
        globalConfigAccount.fundingIntervalSecs,
        testParams.fundingIntervalSecs,
        "Funding interval seconds should match"
      );

      console.log("Global Config Parameters:", {
        authority: globalConfigAccount.authority.toBase58(),
        tradingPaused: globalConfigAccount.tradingPaused,
        takerFeeBps: globalConfigAccount.takerFeeBps,
        makerRebateBps: globalConfigAccount.makerRebateBps,
        liqPenaltyBps: globalConfigAccount.liqPenaltyBps,
        oracleBandBps: globalConfigAccount.oracleBandBps,
        fundingIntervalSecs: globalConfigAccount.fundingIntervalSecs,
      });

      const requestQueueAccount = await program.account.requestQueue.fetch(
        requestQueue
      );

      assert.equal(requestQueueAccount.header.count, 0);
      assert.equal(requestQueueAccount.header.head, 0);
      assert.equal(requestQueueAccount.header.tail, 0);

      const eventQueueAccount = await program.account.eventQueue.fetch(
        eventQueue
      );

      assert.equal(eventQueueAccount.header.count, 0);
      assert.equal(eventQueueAccount.header.head, 0);
      assert.equal(eventQueueAccount.header.tail, 0);

      const marginPoolAccount = await getAccount(
        provider.connection,
        marginPool
      );
      assert.equal(
        marginPoolAccount.owner.toBase58(),
        globalConfig.toBase58()
      );

      const insuranceFundAccount = await getAccount(
        provider.connection,
        insuranceFund
      );
      assert.equal(
        insuranceFundAccount.owner.toBase58(),
        globalConfig.toBase58()
      );

      const feeVaultAccount = await getAccount(
        provider.connection,
        feeVault
      );
      assert.equal(
        feeVaultAccount.owner.toBase58(),
        globalConfig.toBase58()
      );

      console.log("All accounts and parameters verified successfully!");
    });

    it("Should allow different parameter values", async () => {
      const differentParams = {
        tradingPaused: true,
        takerFeeBps: 20,
        makerRebateBps: 10,
        liqPenaltyBps: 1000,
        oracleBandBps: 200,
        fundingIntervalSecs: 7200,
      };

      const [globalConfig] = PublicKey.findProgramAddressSync(
        [Buffer.from("global-config")],
        program.programId
      );

      const [requestQueue] = PublicKey.findProgramAddressSync(
        [Buffer.from("request-queue")],
        program.programId
      );

      const [eventQueue] = PublicKey.findProgramAddressSync(
        [Buffer.from("event-queue")],
        program.programId
      );

      const marginPool = getAssociatedTokenAddressSync(
        usdcMint,
        globalConfig,
        true
      );

      const insuranceFund = getAssociatedTokenAddressSync(
        usdcMint,
        globalConfig,
        true
      );

      const feeVault = getAssociatedTokenAddressSync(
        usdcMint,
        globalConfig,
        true
      );

      const tx = await program.methods
        .initializeGlobalConfig(
          differentParams.tradingPaused,
          differentParams.takerFeeBps,
          differentParams.makerRebateBps,
          differentParams.liqPenaltyBps,
          differentParams.oracleBandBps,
          differentParams.fundingIntervalSecs
        )
        .accounts({
          admin: admin.publicKey,
          tokenMint: usdcMint,
          marginPool,
          insuranceFund,
          feeVault,
          globalConfig,
          requestQueue,
          eventQueue,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .rpc();

      console.log("Updated config with different parameters:", tx);
    });
  });
});
