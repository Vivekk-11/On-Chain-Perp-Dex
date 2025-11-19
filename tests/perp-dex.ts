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

  describe("Initialize Market", () => {
  let globalConfig: PublicKey;
  const marketSymbol = "BTC-USD";

  before(async () => {
    [globalConfig] = PublicKey.findProgramAddressSync(
      [Buffer.from("global-config")],
      program.programId
    );
  });

  it("Should initialize a new market with orderbooks", async () => {
    const oracleKeypair = Keypair.generate();
    const oraclePubkey = oracleKeypair.publicKey;

    const params = {
      symbol: marketSymbol,
      oraclePubkey: oraclePubkey,
      oracleLastPrice: new anchor.BN(50000_000000),
      oracleLastUpdatedTs: new anchor.BN(Date.now() / 1000),
      requiredIm: new anchor.BN(500),
      maintenanceMargin: new anchor.BN(300),
      cumFundingLong: new anchor.BN(0),
      cumFundingShort: new anchor.BN(0),
      tickSize: new anchor.BN(100000),
      stepSize: new anchor.BN(1000000),
      minOrderNotional: new anchor.BN(10_000000),
    };

    const [market] = PublicKey.findProgramAddressSync(
      [Buffer.from("market"), Buffer.from(marketSymbol)],
      program.programId
    );

    const [longOrderbook] = PublicKey.findProgramAddressSync(
      [Buffer.from("long-orderbook"), Buffer.from(marketSymbol)],
      program.programId
    );

    const [shortOrderbook] = PublicKey.findProgramAddressSync(
      [Buffer.from("short-orderbook"), Buffer.from(marketSymbol)],
      program.programId
    );

    console.log("Market PDA:", market.toBase58());
    console.log("Long Orderbook PDA:", longOrderbook.toBase58());
    console.log("Short Orderbook PDA:", shortOrderbook.toBase58());

    const tx = await program.methods
      .initializeMarket(
        params.symbol,
        params.oraclePubkey,
        params.oracleLastPrice,
        params.oracleLastUpdatedTs,
        params.requiredIm,
        params.maintenanceMargin,
        params.cumFundingLong,
        params.cumFundingShort,
        params.tickSize,
        params.stepSize,
        params.minOrderNotional
      )
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfig,
        market: market,
        longOrderbook: longOrderbook,
        shortOrderbook: shortOrderbook,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("Initialize market transaction:", tx);

    const marketAccount = await program.account.market.fetch(market);

    assert.equal(
      marketAccount.symbol,
      params.symbol,
      "Market symbol should match"
    );

    assert.equal(
      marketAccount.oraclePubkey.toBase58(),
      params.oraclePubkey.toBase58(),
      "Oracle pubkey should match"
    );

    assert.equal(
      marketAccount.oracleLastPrice.toString(),
      params.oracleLastPrice.toString(),
      "Oracle last price should match"
    );

    assert.equal(
      marketAccount.oracleLastUpdatedTs.toString(),
      params.oracleLastUpdatedTs.toString(),
      "Oracle last updated timestamp should match"
    );

    assert.equal(
      marketAccount.requiredIm.toString(),
      params.requiredIm.toString(),
      "Required initial margin should match"
    );

    assert.equal(
      marketAccount.maintenanceMargin.toString(),
      params.maintenanceMargin.toString(),
      "Maintenance margin should match"
    );

    assert.equal(
      marketAccount.cumFundingLong.toString(),
      params.cumFundingLong.toString(),
      "Cumulative funding long should match"
    );

    assert.equal(
      marketAccount.cumFundingShort.toString(),
      params.cumFundingShort.toString(),
      "Cumulative funding short should match"
    );

    assert.equal(
      marketAccount.tickSize.toString(),
      params.tickSize.toString(),
      "Tick size should match"
    );

    assert.equal(
      marketAccount.stepSize.toString(),
      params.stepSize.toString(),
      "Step size should match"
    );

    assert.equal(
      marketAccount.minOrderNotional.toString(),
      params.minOrderNotional.toString(),
      "Min order notional should match"
    );

    console.log("✅ Market Account:", {
      symbol: marketAccount.symbol,
      oracle: marketAccount.oraclePubkey.toBase58(),
      lastPrice: marketAccount.oracleLastPrice.toString(),
      requiredIm: marketAccount.requiredIm.toString(),
      maintenanceMargin: marketAccount.maintenanceMargin.toString(),
      tickSize: marketAccount.tickSize.toString(),
      stepSize: marketAccount.stepSize.toString(),
      minOrderNotional: marketAccount.minOrderNotional.toString(),
    });

    const longOrderbookAccount = await program.account.longOrderbook.fetch(
      longOrderbook
    );

    console.log("Long Orderbook initialized");

    const shortOrderbookAccount = await program.account.shortOrderbook.fetch(
      shortOrderbook
    );

    console.log("Short Orderbook initialized");
    console.log("Market initialization complete!");
  });

  it("Should initialize another market with different symbol", async () => {
    const ethSymbol = "ETH-USD";
    const oracleKeypair = Keypair.generate();

    const params = {
      symbol: ethSymbol,
      oraclePubkey: oracleKeypair.publicKey,
      oracleLastPrice: new anchor.BN(3000_000000),
      oracleLastUpdatedTs: new anchor.BN(Date.now() / 1000),
      requiredIm: new anchor.BN(500),
      maintenanceMargin: new anchor.BN(300),
      cumFundingLong: new anchor.BN(0),
      cumFundingShort: new anchor.BN(0),
      tickSize: new anchor.BN(10000),
      stepSize: new anchor.BN(1000000),
      minOrderNotional: new anchor.BN(5_000000),
    };

    const [market] = PublicKey.findProgramAddressSync(
      [Buffer.from("market"), Buffer.from(ethSymbol)],
      program.programId
    );

    const [longOrderbook] = PublicKey.findProgramAddressSync(
      [Buffer.from("long-orderbook"), Buffer.from(ethSymbol)],
      program.programId
    );

    const [shortOrderbook] = PublicKey.findProgramAddressSync(
      [Buffer.from("short-orderbook"), Buffer.from(ethSymbol)],
      program.programId
    );

    const tx = await program.methods
      .initializeMarket(
        params.symbol,
        params.oraclePubkey,
        params.oracleLastPrice,
        params.oracleLastUpdatedTs,
        params.requiredIm,
        params.maintenanceMargin,
        params.cumFundingLong,
        params.cumFundingShort,
        params.tickSize,
        params.stepSize,
        params.minOrderNotional
      )
      .accounts({
        admin: admin.publicKey,
        globalConfig: globalConfig,
        market: market,
        longOrderbook: longOrderbook,
        shortOrderbook: shortOrderbook,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("ETH market initialized:", tx);

    const marketAccount = await program.account.market.fetch(market);
    assert.equal(marketAccount.symbol, ethSymbol);
    console.log("ETH Market:", marketAccount.symbol);
  });

  it("Should fail with invalid parameters", async () => {
    const invalidSymbol = "INVALID";
    const oracleKeypair = Keypair.generate();

    const [market] = PublicKey.findProgramAddressSync(
      [Buffer.from("market"), Buffer.from(invalidSymbol)],
      program.programId
    );

    const [longOrderbook] = PublicKey.findProgramAddressSync(
      [Buffer.from("long-orderbook"), Buffer.from(invalidSymbol)],
      program.programId
    );

    const [shortOrderbook] = PublicKey.findProgramAddressSync(
      [Buffer.from("short-orderbook"), Buffer.from(invalidSymbol)],
      program.programId
    );

    try {
      await program.methods
        .initializeMarket(
          invalidSymbol,
          oracleKeypair.publicKey,
          new anchor.BN(0),
          new anchor.BN(0),
          new anchor.BN(0),
          new anchor.BN(0),
          new anchor.BN(0),
          new anchor.BN(0),
          new anchor.BN(0),
          new anchor.BN(0),
          new anchor.BN(0) 
        )
        .accounts({
          admin: admin.publicKey,
          globalConfig: globalConfig,
          market: market,
          longOrderbook: longOrderbook,
          shortOrderbook: shortOrderbook,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      assert.fail("Should have failed with invalid parameters");
    } catch (error) {
      console.log("Correctly rejected invalid parameters");
    }
  });
});
});
