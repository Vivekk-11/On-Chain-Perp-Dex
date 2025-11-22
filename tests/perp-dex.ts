import * as anchor from "@coral-xyz/anchor";
import BN from "bn.js";
import { Program } from "@coral-xyz/anchor";
import type { PerpDex } from "../target/types/perp_dex";
import { PublicKey, Keypair, ComputeBudgetProgram } from "@solana/web3.js";
import {
    getAssociatedTokenAddressSync,
    createMint,
    getAccount,
    mintTo,
    getOrCreateAssociatedTokenAccount,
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

            const [marginPool] = PublicKey.findProgramAddressSync(
                [Buffer.from("margin-pool"), globalConfig.toBuffer()],
                program.programId
            );

            const [insuranceFund] = PublicKey.findProgramAddressSync(
                [Buffer.from("insurance-fund"), globalConfig.toBuffer()],
                program.programId
            );

            const [feeVault] = PublicKey.findProgramAddressSync(
                [Buffer.from("fee-vault"), globalConfig.toBuffer()],
                program.programId
            );

            const tx = await program.methods
                .initializeGlobal(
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
                })
                .rpc();

            console.log("Initialize transaction signature:", tx);

            const globalConfigAccount = await program.account.globalConfig.fetch(
                globalConfig
            );

            assert.equal(
                globalConfigAccount.admin.toBase58(),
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
                authority: globalConfigAccount.admin.toBase58(),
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
            assert.equal(marginPoolAccount.owner.toBase58(), globalConfig.toBase58());

            const insuranceFundAccount = await getAccount(
                provider.connection,
                insuranceFund
            );
            assert.equal(
                insuranceFundAccount.owner.toBase58(),
                globalConfig.toBase58()
            );

            const feeVaultAccount = await getAccount(provider.connection, feeVault);
            assert.equal(feeVaultAccount.owner.toBase58(), globalConfig.toBase58());

            console.log("All accounts and parameters verified successfully!");
        });

        // TODO: add the update global config test!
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
                oracleLastPrice: new BN(50000_000000),
                oracleLastUpdatedTs: new BN(Date.now() / 1000),
                requiredIm: new BN(500),
                maintenanceMargin: new BN(300),
                cumFundingLong: new BN(0),
                cumFundingShort: new BN(0),
                tickSize: new BN(100000),
                stepSize: new BN(1000000),
                minOrderNotional: new BN(10_000000),
            };

            const [market] = PublicKey.findProgramAddressSync(
                [Buffer.from("market"), Buffer.from(marketSymbol)],
                program.programId
            );

            const [longOrderbook] = PublicKey.findProgramAddressSync(
                [Buffer.from("long-orderbook"), market.toBuffer()],
                program.programId
            );

            const [shortOrderbook] = PublicKey.findProgramAddressSync(
                [Buffer.from("short-orderbook"), market.toBuffer()],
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

            console.log("Market Account:", {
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
                oracleLastPrice: new BN(3000_000000),
                oracleLastUpdatedTs: new BN(Date.now() / 1000),
                requiredIm: new BN(500),
                maintenanceMargin: new BN(300),
                cumFundingLong: new BN(0),
                cumFundingShort: new BN(0),
                tickSize: new BN(10000),
                stepSize: new BN(1000000),
                minOrderNotional: new BN(5_000000),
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
                        new BN(0),
                        new BN(0),
                        new BN(0),
                        new BN(0),
                        new BN(0),
                        new BN(0),
                        new BN(0),
                        new BN(0),
                        new BN(0)
                    )
                    .accounts({
                        admin: admin.publicKey,
                    })
                    .rpc();

                assert.fail("Should have failed with invalid parameters");
            } catch (error) {
                console.log("Correctly rejected invalid parameters");
            }
        });
    });

    describe("Initialize User", () => {
        let user1: Keypair;
        let user2: Keypair;

        before(async () => {
            user1 = Keypair.generate();
            user2 = Keypair.generate();

            const airdropTx1 = await provider.connection.requestAirdrop(
                user1.publicKey,
                2 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx1);

            const airdropTx2 = await provider.connection.requestAirdrop(
                user2.publicKey,
                2 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx2);

            console.log("User 1:", user1.publicKey.toBase58());
            console.log("User 2:", user2.publicKey.toBase58());
        });

        it("Should initialize first user with name", async () => {
            const userName = "Alice";

            const [userPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user1.publicKey.toBuffer()],
                program.programId
            );

            const userAta = getAssociatedTokenAddressSync(usdcMint, userPda, true);

            console.log("User PDA:", userPda.toBase58());
            console.log("User ATA:", userAta.toBase58());

            const tx = await program.methods
                .initializeUser(userName)
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            console.log("Initialize user transaction:", tx);

            const userAccount = await program.account.user.fetch(userPda);

            assert.equal(
                userAccount.owner.toBase58(),
                user1.publicKey.toBase58(),
                "User owner should match signer"
            );

            assert.equal(userAccount.name, userName, "User name should match");

            assert.equal(
                userAccount.balance.toString(),
                "0",
                "Initial balance should be 0"
            );

            assert.equal(
                userAccount.lockedBalance.toString(),
                "0",
                "Initial locked balance should be 0"
            );

            console.log("User Account:", {
                owner: userAccount.owner.toBase58(),
                name: userAccount.name,
                balance: userAccount.balance.toString(),
                lockedBalance: userAccount.lockedBalance.toString(),
            });

            const ataAccount = await getAccount(provider.connection, userAta);

            assert.equal(
                ataAccount.owner.toBase58(),
                userPda.toBase58(),
                "ATA owner should be user PDA"
            );

            assert.equal(
                ataAccount.mint.toBase58(),
                usdcMint.toBase58(),
                "ATA mint should be USDC"
            );

            assert.equal(
                ataAccount.amount.toString(),
                "0",
                "Initial ATA balance should be 0"
            );

            console.log("User ATA created successfully");
        });

        it("Should initialize second user with different name", async () => {
            const userName = "Bob";

            const [userPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user2.publicKey.toBuffer()],
                program.programId
            );

            const userAta = getAssociatedTokenAddressSync(usdcMint, userPda, true);

            const tx = await program.methods
                .initializeUser(userName)
                .accounts({
                    signer: user2.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user2])
                .rpc();

            console.log("Second user initialized:", tx);

            const userAccount = await program.account.user.fetch(userPda);

            assert.equal(userAccount.name, userName);
            assert.equal(userAccount.owner.toBase58(), user2.publicKey.toBase58());

            console.log("User 2:", {
                name: userAccount.name,
                owner: userAccount.owner.toBase58(),
            });
        });

        it("Should fail to initialize same user twice", async () => {
            const [userPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user1.publicKey.toBuffer()],
                program.programId
            );

            const userAta = getAssociatedTokenAddressSync(usdcMint, userPda, true);

            try {
                await program.methods
                    .initializeUser("Alice Again")
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed - user already exists");
            } catch (error) {
                assert.include(
                    error.message.toLowerCase(),
                    "already in use",
                    "Should fail with account already in use error"
                );
                console.log("Correctly rejected duplicate user initialization");
            }
        });

        it("Should initialize user with empty name", async () => {
            const user3 = Keypair.generate();

            const airdropTx = await provider.connection.requestAirdrop(
                user3.publicKey,
                2 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx);

            const [userPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user3.publicKey.toBuffer()],
                program.programId
            );

            const userAta = getAssociatedTokenAddressSync(usdcMint, userPda, true);

            const tx = await program.methods
                .initializeUser("")
                .accounts({
                    signer: user3.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user3])
                .rpc();

            console.log("User with empty name initialized:", tx);

            const userAccount = await program.account.user.fetch(userPda);
            assert.equal(userAccount.name, "");
            console.log("Empty name accepted");
        });

        it("Should initialize user with long name", async () => {
            const user4 = Keypair.generate();

            const airdropTx = await provider.connection.requestAirdrop(
                user4.publicKey,
                2 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx);

            const longName = "A".repeat(50);

            const [userPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user4.publicKey.toBuffer()],
                program.programId
            );

            const userAta = getAssociatedTokenAddressSync(usdcMint, userPda, true);

            try {
                const tx = await program.methods
                    .initializeUser(longName)
                    .accounts({
                        signer: user4.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user4])
                    .rpc();

                console.log("Long name accepted:", tx);

                const userAccount = await program.account.user.fetch(userPda);
                assert.equal(userAccount.name.length, 50);
            } catch (error) {
                console.log("Long name rejected (if you have validation)");
            }
        });

        after(() => {
            console.log("User 1 (Alice):", user1.publicKey.toBase58());
            console.log("User 2 (Bob):", user2.publicKey.toBase58());
        });
    });

    describe("User Deposit", () => {
        let user1: Keypair;
        let user1Pda: PublicKey;
        let user1Ata: PublicKey;
        let user1WalletAta: PublicKey;

        before(async () => {
            user1 = Keypair.generate();

            const airdropTx = await provider.connection.requestAirdrop(
                user1.publicKey,
                5 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx);

            [user1Pda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user1.publicKey.toBuffer()],
                program.programId
            );

            user1Ata = getAssociatedTokenAddressSync(usdcMint, user1Pda, true);

            const walletAtaAccount = await getOrCreateAssociatedTokenAccount(
                provider.connection,
                admin.payer,
                usdcMint,
                user1.publicKey
            );
            user1WalletAta = walletAtaAccount.address;

            await program.methods
                .initializeUser("TestUser")
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            const mintAmount = 10000_000000;
            await mintTo(
                provider.connection,
                admin.payer,
                usdcMint,
                user1WalletAta,
                admin.publicKey,
                mintAmount
            );

            console.log("User initialized and funded with USDC");
        });

        it("Should deposit USDC from wallet to user account", async () => {
            const depositAmount = new BN(1000_000000);

            const userWalletBefore = await getAccount(
                provider.connection,
                user1WalletAta
            );
            const userAtaBefore = await getAccount(provider.connection, user1Ata);
            const userAccountBefore = await program.account.user.fetch(user1Pda);

            console.log("Before deposit:");
            console.log("  Wallet ATA:", userWalletBefore.amount.toString());
            console.log("  User ATA:", userAtaBefore.amount.toString());
            console.log("  User balance:", userAccountBefore.balance.toString());

            const tx = await program.methods
                .deposit(depositAmount)
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            console.log("Deposit transaction:", tx);

            const userWalletAfter = await getAccount(
                provider.connection,
                user1WalletAta
            );
            const userAtaAfter = await getAccount(provider.connection, user1Ata);
            const userAccountAfter = await program.account.user.fetch(user1Pda);

            console.log("After deposit:");
            console.log("  Wallet ATA:", userWalletAfter.amount.toString());
            console.log("  User ATA:", userAtaAfter.amount.toString());
            console.log("  User balance:", userAccountAfter.balance.toString());

            assert.equal(
                userWalletAfter.amount.toString(),
                (
                    BigInt(userWalletBefore.amount.toString()) -
                    BigInt(depositAmount.toString())
                ).toString(),
                "Wallet should decrease by deposit amount"
            );

            assert.equal(
                userAtaAfter.amount.toString(),
                (
                    BigInt(userAtaBefore.amount.toString()) +
                    BigInt(depositAmount.toString())
                ).toString(),
                "User ATA should increase by deposit amount"
            );

            assert.equal(
                userAccountAfter.balance.toString(),
                (
                    BigInt(userAccountBefore.balance.toString()) +
                    BigInt(depositAmount.toString())
                ).toString(),
                "User balance should increase by deposit amount"
            );

            console.log("Deposit successful - all balances updated correctly");
        });

        it("Should deposit multiple times", async () => {
            const depositAmount1 = new BN(500_000000);
            const depositAmount2 = new BN(250_000000);

            await program.methods
                .deposit(depositAmount1)
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            const userAfterFirst = await program.account.user.fetch(user1Pda);
            const balanceAfterFirst = userAfterFirst.balance;

            await program.methods
                .deposit(depositAmount2)
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            const userAfterSecond = await program.account.user.fetch(user1Pda);

            assert.equal(
                userAfterSecond.balance.toString(),
                (
                    BigInt(balanceAfterFirst.toString()) +
                    BigInt(depositAmount2.toString())
                ).toString(),
                "Balance should accumulate across deposits"
            );

            console.log("Multiple deposits work correctly");
        });

        it("Should fail to deposit zero amount", async () => {
            try {
                await program.methods
                    .deposit(new BN(0))
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed with zero amount");
            } catch (error) {
                console.log("Correctly rejected zero deposit");
            }
        });

        it("Should fail to deposit more than wallet balance", async () => {
            const userWallet = await getAccount(provider.connection, user1WalletAta);
            const excessiveAmount = new BN(
                (BigInt(userWallet.amount.toString()) + BigInt(1_000000)).toString()
            );

            try {
                await program.methods
                    .deposit(excessiveAmount)
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed - insufficient funds");
            } catch (error) {
                assert.include(
                    error.message.toLowerCase(),
                    "insufficient",
                    "Should fail with insufficient funds"
                );
                console.log("Correctly rejected excessive deposit");
            }
        });

        it("Should fail with wrong user ATA", async () => {
            const wrongUser = Keypair.generate();
            const [wrongUserPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), wrongUser.publicKey.toBuffer()],
                program.programId
            );
            const wrongAta = getAssociatedTokenAddressSync(
                usdcMint,
                wrongUserPda,
                true
            );

            try {
                await program.methods
                    .deposit(new BN(100_000000))
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed with wrong ATA");
            } catch (error) {
                console.log("Correctly rejected wrong user ATA");
            }
        });
    });

    describe("Place Order", () => {
        let user1: Keypair;
        let user1Pda: PublicKey;
        let user1Ata: PublicKey;
        let user1WalletAta: PublicKey;
        const marketSymbol = "BTC-USD";
        let market: PublicKey;
        let requestQueue: PublicKey;
        let globalConfig: PublicKey;
        let marginPool: PublicKey;

        before(async () => {
            user1 = Keypair.generate();

            const airdropTx = await provider.connection.requestAirdrop(
                user1.publicKey,
                5 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx);

            [user1Pda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user1.publicKey.toBuffer()],
                program.programId
            );

            user1Ata = getAssociatedTokenAddressSync(usdcMint, user1Pda, true);

            const walletAtaAccount = await getOrCreateAssociatedTokenAccount(
                provider.connection,
                admin.payer,
                usdcMint,
                user1.publicKey
            );
            user1WalletAta = walletAtaAccount.address;

            [globalConfig] = PublicKey.findProgramAddressSync(
                [Buffer.from("global-config")],
                program.programId
            );

            [market] = PublicKey.findProgramAddressSync(
                [Buffer.from("market"), Buffer.from(marketSymbol)],
                program.programId
            );

            [requestQueue] = PublicKey.findProgramAddressSync(
                [Buffer.from("request-queue")],
                program.programId
            );

            [marginPool] = PublicKey.findProgramAddressSync(
                [Buffer.from("margin-pool"), globalConfig.toBuffer()],
                program.programId
            );

            await program.methods
                .initializeUser("Trader 1")
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            const mintAmount = 10000_000000;
            await mintTo(
                provider.connection,
                admin.payer,
                usdcMint,
                user1WalletAta,
                admin.publicKey,
                mintAmount
            );

            const depositAmount = 5000_000000;
            await program.methods
                .deposit(new BN(depositAmount))
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            console.log("Trader 1 initialized and funded");
            console.log("User balance after deposit:", depositAmount);
        });

        it("Should place a long market order", async () => {
            const [userPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user1Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const orderParams = {
                leverage: new BN(10),
                margin: new BN(100_000000),
                marketSymbol: marketSymbol,
                side: { long: {} },
                orderType: { market: {} },
                limitPrice: null,
            };

            console.log("Placing long market order:");
            console.log("  Leverage:", orderParams.leverage.toString());
            console.log("  Margin:", orderParams.margin.toString());
            console.log(
                "  Position size:",
                orderParams.leverage.toNumber() * orderParams.margin.toNumber()
            );

            const userBefore = await program.account.user.fetch(user1Pda);
            const requestQueueBefore = await program.account.requestQueue.fetch(
                requestQueue
            );

            console.log("Before order:");
            console.log("  User balance:", userBefore.balance.toString());
            console.log(
                "  User locked balance:",
                userBefore.lockedBalance.toString()
            );
            console.log("  Request queue count:", requestQueueBefore.header.count);

            const tx = await program.methods
                .placeOrder(
                    orderParams.leverage,
                    orderParams.margin,
                    orderParams.marketSymbol,
                    orderParams.limitPrice,
                    orderParams.side,
                    orderParams.orderType
                )
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            console.log("Place order transaction:", tx);

            const userAfter = await program.account.user.fetch(user1Pda);
            const requestQueueAfter = await program.account.requestQueue.fetch(
                requestQueue
            );

            console.log("After order:");
            console.log("  User balance:", userAfter.balance.toString());
            console.log("  User locked balance:", userAfter.lockedBalance.toString());
            console.log("  Request queue count:", requestQueueAfter.header.count);

            assert.equal(
                userAfter.balance.toString(),
                (
                    BigInt(userBefore.balance.toString()) -
                    BigInt(orderParams.margin.toString())
                ).toString(),
                "Balance should decrease by margin amount"
            );

            assert.equal(
                userAfter.lockedBalance.toString(),
                (
                    BigInt(userBefore.lockedBalance.toString()) +
                    BigInt(orderParams.margin.toString())
                ).toString(),
                "Locked balance should increase by margin amount"
            );

            assert.equal(
                requestQueueAfter.header.count,
                requestQueueBefore.header.count + 1,
                "Request queue count should increase by 1"
            );

            const requestItem =
                requestQueueAfter.items[requestQueueAfter.header.tail - 1];
            assert.equal(
                requestItem.owner.toBase58(),
                user1.publicKey.toString(),
                "Request owner should match"
            );
            assert.equal(
                requestItem.initialMargin.toString(),
                orderParams.margin.toString(),
                "Request margin should match"
            );
            assert.equal(
                requestItem.leverage.toString(),
                orderParams.leverage.toString(),
                "Request leverage should match"
            );

            console.log("Long market order placed successfully");
        });

        it("Should place a short limit order", async () => {
            const [userPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user1Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const orderParams = {
                leverage: new BN(5),
                margin: new BN(200_000000),
                marketSymbol: marketSymbol,
                side: { short: {} },
                orderType: { limit: {} },
                limitPrice: new BN(51000_000000),
            };

            const tx = await program.methods
                .placeOrder(
                    orderParams.leverage,
                    orderParams.margin,
                    orderParams.marketSymbol,
                    orderParams.limitPrice,
                    orderParams.side,
                    orderParams.orderType
                )
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            console.log("Short limit order placed:", tx);

            const requestQueueAfter = await program.account.requestQueue.fetch(
                requestQueue
            );
            const requestItem =
                requestQueueAfter.items[requestQueueAfter.header.tail - 1];

            assert.deepEqual(requestItem.side, { short: {} });
            console.log("Short limit order verified");
        });

        it("Should fail to place order with insufficient balance", async () => {
            const [userPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user1Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const userAccount = await program.account.user.fetch(user1Pda);
            const excessiveMargin = new BN(
                (BigInt(userAccount.balance.toString()) + BigInt(1_000000)).toString()
            );

            try {
                await program.methods
                    .placeOrder(
                        new BN(10),
                        excessiveMargin,
                        marketSymbol,
                        null,
                        { long: {} },
                        { market: {} }
                    )
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed - insufficient balance");
            } catch (error) {
                console.log("Correctly rejected order with insufficient balance");
            }
        });

        it("Should fail to place limit order without price", async () => {
            const [userPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user1Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            try {
                await program.methods
                    .placeOrder(
                        new BN(10),
                        new BN(100_000000),
                        marketSymbol,
                        null,
                        { long: {} },
                        { limit: {} }
                    )
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed - limit order needs price");
            } catch (error) {
                console.log("Correctly rejected limit order without price");
            }
        });

        it("Should fail with insufficient margin", async () => {
            const [userPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user1Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const marketAccount = await program.account.market.fetch(market);
            const requiredIm = marketAccount.requiredIm;

            const positionSize = new BN(1000_000000);
            const leverage = new BN(100);
            const insufficientMargin = new BN(1_000000);

            try {
                await program.methods
                    .placeOrder(
                        leverage,
                        insufficientMargin,
                        marketSymbol,
                        null,
                        { long: {} },
                        { market: {} }
                    )
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed - insufficient margin");
            } catch (error) {
                console.log("Correctly rejected order with insufficient margin");
            }
        });
    });

    describe("Match Order - Market Orders", () => {
        let user1: Keypair;
        let user2: Keypair;
        let user1Pda: PublicKey;
        let user2Pda: PublicKey;
        let user1Positions: PublicKey;
        let user2Positions: PublicKey;
        let cranker: Keypair;
        const marketSymbol = "BTC-USD";
        let market: PublicKey;
        let requestQueue: PublicKey;
        let eventQueue: PublicKey;
        let longOrderbook: PublicKey;
        let shortOrderbook: PublicKey;
        let globalConfig: PublicKey;

        before(async () => {
            cranker = Keypair.generate();
            const crankerAirdrop = await provider.connection.requestAirdrop(
                cranker.publicKey,
                5 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(crankerAirdrop);

            user1 = Keypair.generate();
            const user1Airdrop = await provider.connection.requestAirdrop(
                user1.publicKey,
                5 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(user1Airdrop);

            [user1Pda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user1.publicKey.toBuffer()],
                program.programId
            );

            user2 = Keypair.generate();
            const user2Airdrop = await provider.connection.requestAirdrop(
                user2.publicKey,
                5 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(user2Airdrop);

            [user2Pda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user2.publicKey.toBuffer()],
                program.programId
            );

            await program.methods
                .initializeUser("User1")
                .accounts({ signer: user1.publicKey, tokenMint: usdcMint })
                .signers([user1])
                .rpc();

            await program.methods
                .initializeUser("User2")
                .accounts({ signer: user2.publicKey, tokenMint: usdcMint })
                .signers([user2])
                .rpc();

            const user1WalletAtaAccount = await getOrCreateAssociatedTokenAccount(
                provider.connection,
                admin.payer,
                usdcMint,
                user1.publicKey
            );
            const user1WalletAta = user1WalletAtaAccount.address;

            const user2WalletAtaAccount = await getOrCreateAssociatedTokenAccount(
                provider.connection,
                admin.payer,
                usdcMint,
                user2.publicKey
            );
            const user2WalletAta = user2WalletAtaAccount.address;

            await mintTo(
                provider.connection,
                admin.payer,
                usdcMint,
                user1WalletAta,
                admin.publicKey,
                10000_000000
            );

            await mintTo(
                provider.connection,
                admin.payer,
                usdcMint,
                user2WalletAta,
                admin.publicKey,
                10000_000000
            );

            await program.methods
                .deposit(new BN(5000_000000))
                .accounts({ signer: user1.publicKey, tokenMint: usdcMint })
                .signers([user1])
                .rpc();

            await program.methods
                .deposit(new BN(5000_000000))
                .accounts({ signer: user2.publicKey, tokenMint: usdcMint })
                .signers([user2])
                .rpc();

            [market] = PublicKey.findProgramAddressSync(
                [Buffer.from("market"), Buffer.from(marketSymbol)],
                program.programId
            );

            [requestQueue] = PublicKey.findProgramAddressSync(
                [Buffer.from("request-queue")],
                program.programId
            );

            [eventQueue] = PublicKey.findProgramAddressSync(
                [Buffer.from("event-queue")],
                program.programId
            );

            [longOrderbook] = PublicKey.findProgramAddressSync(
                [Buffer.from("long-orderbook"), market.toBuffer()],
                program.programId
            );

            [shortOrderbook] = PublicKey.findProgramAddressSync(
                [Buffer.from("short-orderbook"), market.toBuffer()],
                program.programId
            );

            [globalConfig] = PublicKey.findProgramAddressSync(
                [Buffer.from("global-config")],
                program.programId
            );

            [user1Positions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user1Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            [user2Positions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user2Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            console.log("Market order test setup complete");

            try {
                await program.account.market.fetch(market);
                console.log("Market already exists");
            } catch (e) {
                const oracle = Keypair.generate();

                const params = {
                    symbol: marketSymbol,
                    oraclePubkey: oracle.publicKey,
                    oracleLastPrice: new BN(50000_000000),
                    oracleLastUpdatedTs: new BN(Date.now() / 1000),
                    requiredIm: new BN(500),
                    maintenanceMargin: new BN(300),
                    cumFundingLong: new BN(0),
                    cumFundingShort: new BN(0),
                    tickSize: new BN(100000),
                    stepSize: new BN(1000000),
                    minOrderNotional: new BN(10_000000),
                };

                await program.methods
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
                    })
                    .rpc();

                console.log("Market initialized for match order tests");
            }
        });

        it("Should match a long market order with existing short limit orders", async () => {
            console.log("\n=== Placing short limit order (maker) ===");

            await program.methods
                .placeOrder(
                    new BN(10),
                    new BN(100_000000),
                    marketSymbol,
                    new BN(50000_000000),
                    { short: {} },
                    { limit: {} }
                )
                .accounts({ signer: user2.publicKey, tokenMint: usdcMint })
                .signers([user2])
                .rpc();

            let reqQueue = await program.account.requestQueue.fetch(requestQueue);
            let headIndex = reqQueue.header.head;
            let order1 = reqQueue.items[headIndex];

            console.log("Order 1 from queue:", {
                orderId: order1.orderId.toString(),
                owner: order1.owner.toString(),
                side: order1.side
            });

            const [order1OwnerPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), order1.owner.toBuffer()],
                program.programId
            );

            const [order1Positions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), order1OwnerPda.toBuffer(), market.toBuffer()],
                program.programId
            );

            await program.methods
                .matchOrder({
                    marketSymbol,
                    userPubkey: order1.owner,
                    orderId: order1.orderId,
                    side: order1.side,
                    orderType: order1.orderType,
                    positionSize: new BN(1000_000000),
                    ts: new BN(Date.now() / 1000),
                })
                .accountsStrict({
                    offChainCranker: cranker.publicKey,
                    market: market,
                    longOrderbook: longOrderbook,
                    shortOrderbook: shortOrderbook,
                    user: order1OwnerPda,
                    userPositions: order1Positions,
                    globalConfig: globalConfig,
                    requestQueue: requestQueue,
                    eventQueue: eventQueue,
                })


                .signers([cranker])
                .rpc();

            console.log("\n=== Placing long market order (taker) ===");

            await program.methods
                .placeOrder(
                    new BN(10),
                    new BN(100_000000),
                    marketSymbol,
                    null,
                    { long: {} },
                    { market: {} }
                )
                .accounts({ signer: user1.publicKey, tokenMint: usdcMint })
                .signers([user1])
                .rpc();

            reqQueue = await program.account.requestQueue.fetch(requestQueue);
            headIndex = reqQueue.header.head;
            let order2 = reqQueue.items[headIndex];

            console.log("Order 2 from queue:", {
                orderId: order2.orderId.toString(),
                owner: order2.owner.toString(),
                side: order2.side
            });

            const [order2OwnerPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), order2.owner.toBuffer()],
                program.programId
            );

            const [order2Positions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), order2OwnerPda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const eventQueueBefore = await program.account.eventQueue.fetch(eventQueue);

            await program.methods
                .matchOrder({
                    marketSymbol,
                    userPubkey: order2.owner,
                    orderId: order2.orderId,
                    side: order2.side,
                    orderType: order2.orderType,
                    positionSize: new BN(1000_000000),
                    ts: new BN(Date.now() / 1000),
                })
                .accountsStrict({
                    offChainCranker: cranker.publicKey,
                    market: market,
                    longOrderbook: longOrderbook,
                    shortOrderbook: shortOrderbook,
                    user: order2OwnerPda,
                    userPositions: order2Positions,
                    globalConfig: globalConfig,
                    requestQueue: requestQueue,
                    eventQueue: eventQueue,
                })
                .preInstructions([
                    ComputeBudgetProgram.setComputeUnitLimit({ units: 1_400_000 })
                ])

                .signers([cranker])
                .rpc();


            const eventQueueAfter = await program.account.eventQueue.fetch(eventQueue);
            console.log("Event queue count after match:", eventQueueAfter.header.count);

            assert.isTrue(
                eventQueueAfter.header.count > eventQueueBefore.header.count,
                "Event queue should have new fill events"
            );

            const longOrderbookAfter = await program.account.longOrderbook.fetch(
                longOrderbook
            );

            assert.equal(
                longOrderbookAfter.header.leafCount,
                0,
                "Long orderbook should be empty - market order fully filled"
            );

        });

        it("Should fail market order when no matching limit orders exist", async () => {
            console.log("\n=== Placing market order with no liquidity ===");

            await program.methods
                .placeOrder(
                    new BN(10),
                    new BN(100_000000),
                    marketSymbol,
                    null,
                    { long: {} },
                    { market: {} }
                )
                .accounts({ signer: user1.publicKey, tokenMint: usdcMint })
                .signers([user1])
                .rpc();

            let reqQueue = await program.account.requestQueue.fetch(requestQueue);
            let headIndex = reqQueue.header.head;
            let order = reqQueue.items[headIndex];
            console.log("Order from queue:", order.orderId.toString());

            const [orderOwnerPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), order.owner.toBuffer()],
                program.programId
            );

            const [orderPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), orderOwnerPda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const eventQueueBefore = await program.account.eventQueue.fetch(eventQueue);
            const eventCountBefore = eventQueueBefore.header.count;

            await program.methods
                .matchOrder({
                    marketSymbol,
                    userPubkey: order.owner,
                    orderId: order.orderId,
                    side: order.side,
                    orderType: order.orderType,
                    positionSize: new BN(1000_000000),
                    ts: new BN(Date.now() / 1000),
                })
                .accountsStrict({
                    offChainCranker: cranker.publicKey,
                    market: market,
                    longOrderbook: longOrderbook,
                    shortOrderbook: shortOrderbook,
                    user: orderOwnerPda,
                    userPositions: orderPositions,
                    globalConfig: globalConfig,
                    requestQueue: requestQueue,
                    eventQueue: eventQueue,
                })

                .signers([cranker])
                .rpc();


            const longOrderbookAfter = await program.account.longOrderbook.fetch(
                longOrderbook
            );

            assert.equal(
                longOrderbookAfter.header.leafCount,
                0,
                "Long orderbook should still be empty - market order not added"
            );

            const eventQueueAfter = await program.account.eventQueue.fetch(eventQueue);
            assert.isTrue(
                eventQueueAfter.header.count > eventCountBefore,
                "Should have event for failed market order"
            );

            const lastEventIndex =
                (eventQueueAfter.header.tail - 1 + eventQueueAfter.header.capacity) %
                eventQueueAfter.header.capacity;
            const lastEvent = eventQueueAfter.items[lastEventIndex];

            assert.equal(
                lastEvent.hasMaker,
                0,
                "Event should indicate no maker (no match)"
            );

        });

        it("Should partially fill market order and NOT add remainder to orderbook", async () => {
            console.log("\n=== Testing partial fill market order ===");

            await program.methods
                .placeOrder(
                    new BN(5),
                    new BN(50_000000),
                    marketSymbol,
                    new BN(50000_000000),
                    { short: {} },
                    { limit: {} }
                )
                .accounts({ signer: user2.publicKey, tokenMint: usdcMint })
                .signers([user2])
                .rpc();

            let reqQueue = await program.account.requestQueue.fetch(requestQueue);
            let headIndex = reqQueue.header.head;
            let order1 = reqQueue.items[headIndex];

            const [order1OwnerPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), order1.owner.toBuffer()],
                program.programId
            );

            const [order1Positions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), order1OwnerPda.toBuffer(), market.toBuffer()],
                program.programId
            );

            await program.methods
                .matchOrder({
                    marketSymbol,
                    userPubkey: order1.owner,
                    orderId: order1.orderId,
                    side: order1.side,
                    orderType: order1.orderType,
                    positionSize: new BN(250_000000),
                    ts: new BN(Date.now() / 1000),
                })
                .accountsStrict({
                    offChainCranker: cranker.publicKey,
                    market: market,
                    longOrderbook: longOrderbook,
                    shortOrderbook: shortOrderbook,
                    user: order1OwnerPda,
                    userPositions: order1Positions,
                    globalConfig: globalConfig,
                    requestQueue: requestQueue,
                    eventQueue: eventQueue,
                })

                .signers([cranker])
                .rpc();

            await program.methods
                .placeOrder(
                    new BN(10),
                    new BN(100_000000),
                    marketSymbol,
                    null,
                    { long: {} },
                    { market: {} }
                )
                .accounts({ signer: user1.publicKey, tokenMint: usdcMint })
                .signers([user1])
                .rpc();

            reqQueue = await program.account.requestQueue.fetch(requestQueue);
            headIndex = reqQueue.header.head;
            let order2 = reqQueue.items[headIndex];

            const [order2OwnerPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), order2.owner.toBuffer()],
                program.programId
            );

            const [order2Positions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), order2OwnerPda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const longOrderbookBefore = await program.account.longOrderbook.fetch(
                longOrderbook
            );
            const countBefore = longOrderbookBefore.header.leafCount;

            await program.methods
                .matchOrder({
                    marketSymbol,
                    userPubkey: order2.owner,
                    orderId: order2.orderId,
                    side: order2.side,
                    orderType: order2.orderType,
                    positionSize: new BN(1000_000000),
                    ts: new BN(Date.now() / 1000),
                })
                .accountsStrict({
                    offChainCranker: cranker.publicKey,
                    market: market,
                    longOrderbook: longOrderbook,
                    shortOrderbook: shortOrderbook,
                    user: order2OwnerPda,
                    userPositions: order2Positions,
                    globalConfig: globalConfig,
                    requestQueue: requestQueue,
                    eventQueue: eventQueue,
                })

                .signers([cranker])
                .rpc();

            const longOrderbookAfter = await program.account.longOrderbook.fetch(
                longOrderbook
            );

            assert.equal(
                longOrderbookAfter.header.leafCount,
                countBefore,
                "Long orderbook count should not increase - market order remainder cancelled"
            );

        });

        it("Should add unfilled limit order to orderbook (for comparison)", async () => {
            console.log("\n=== Testing limit order when no match ===");

            await program.methods
                .resetRequestQueue()
                .accounts({
                    admin: cranker.publicKey,
                })
                .signers([cranker])
                .rpc();

            await program.methods
                .placeOrder(
                    new BN(10),
                    new BN(300_000000),
                    marketSymbol,
                    new BN(49000_000000),
                    { long: {} },
                    { limit: {} }
                )
                .accounts({ signer: user1.publicKey, tokenMint: usdcMint })
                .signers([user1])
                .rpc();

            let reqQueue = await program.account.requestQueue.fetch(requestQueue);
            const order = reqQueue.items[reqQueue.header.head];

            const [orderOwnerPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), order.owner.toBuffer()],
                program.programId
            );

            const [orderPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), orderOwnerPda.toBuffer(), market.toBuffer()],
                program.programId
            );

            const longOrderbookBefore = await program.account.longOrderbook.fetch(
                longOrderbook
            );
            const countBefore = longOrderbookBefore.header.leafCount;

            await program.methods
                .matchOrder({
                    marketSymbol,
                    userPubkey: order.owner,
                    orderId: order.orderId,
                    side: order.side,
                    orderType: order.orderType,
                    positionSize: new BN(1000_000000),
                    ts: new BN(Date.now() / 1000),
                })
                .accountsStrict({
                    offChainCranker: cranker.publicKey,
                    market: market,
                    longOrderbook: longOrderbook,
                    shortOrderbook: shortOrderbook,
                    user: orderOwnerPda,
                    userPositions: orderPositions,
                    globalConfig: globalConfig,
                    requestQueue: requestQueue,
                    eventQueue: eventQueue,
                })

                .signers([cranker])
                .rpc();


            const longOrderbookAfter = await program.account.longOrderbook.fetch(
                longOrderbook
            );

            assert.isTrue(
                longOrderbookAfter.header.leafCount > countBefore,
                "Limit order SHOULD be added to orderbook when unfilled"
            );

        });
    });

    describe("Cancel Order", () => {
        let user1: Keypair;
        let user1Pda: PublicKey;
        let user1WalletAta: PublicKey;

        const marketSymbol = "BTC-USD";
        let market: PublicKey;
        let longOrderbook: PublicKey;
        let shortOrderbook: PublicKey;
        let globalConfig: PublicKey;
        let userPositions: PublicKey;
        let requestQueue: PublicKey;
        let eventQueue: PublicKey;
        let cranker: Keypair;

        const resetRequestQueueIx = async () => {
            await program.methods
                .resetRequestQueue()
                .accounts({
                    admin: cranker.publicKey,
                })
                .signers([cranker])
                .rpc();
        };

        before(async () => {
            user1 = Keypair.generate();

            const airdropTx = await provider.connection.requestAirdrop(
                user1.publicKey,
                5 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx);

            [user1Pda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), user1.publicKey.toBuffer()],
                program.programId
            );

            const walletAtaAccount = await getOrCreateAssociatedTokenAccount(
                provider.connection,
                admin.payer,
                usdcMint,
                user1.publicKey
            );
            user1WalletAta = walletAtaAccount.address;

            await program.methods
                .initializeUser("CancelTestUser")
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            await mintTo(
                provider.connection,
                admin.payer,
                usdcMint,
                user1WalletAta,
                admin.publicKey,
                10000_000000
            );

            await program.methods
                .deposit(new BN(5000_000000))
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            [market] = PublicKey.findProgramAddressSync(
                [Buffer.from("market"), Buffer.from(marketSymbol)],
                program.programId
            );

            [longOrderbook] = PublicKey.findProgramAddressSync(
                [Buffer.from("long-orderbook"), market.toBuffer()],
                program.programId
            );

            [shortOrderbook] = PublicKey.findProgramAddressSync(
                [Buffer.from("short-orderbook"), market.toBuffer()],
                program.programId
            );

            [globalConfig] = PublicKey.findProgramAddressSync(
                [Buffer.from("global-config")],
                program.programId
            );

            [userPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), user1Pda.toBuffer(), market.toBuffer()],
                program.programId
            );

            [requestQueue] = PublicKey.findProgramAddressSync(
                [Buffer.from("request-queue")],
                program.programId
            );

            [eventQueue] = PublicKey.findProgramAddressSync(
                [Buffer.from("event-queue")],
                program.programId
            );

            const marginPoolAta = await getOrCreateAssociatedTokenAccount(
                provider.connection,
                admin.payer,
                usdcMint,
                globalConfig,
                true
            );

            await mintTo(
                provider.connection,
                admin.payer,
                usdcMint,
                marginPoolAta.address,
                admin.publicKey,
                10000_000000
            );

            cranker = Keypair.generate();
            const crankerAirdrop = await provider.connection.requestAirdrop(
                cranker.publicKey,
                2 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(crankerAirdrop);

        });

        const placeAndRestLimitOrder = async (
            side: "long" | "short",
            price: BN,
            margin: BN,
            leverage: BN
        ) => {
            await resetRequestQueueIx();

            await program.methods
                .placeOrder(
                    leverage,
                    margin,
                    marketSymbol,
                    price,
                    side === "long" ? { long: {} } : { short: {} },
                    { limit: {} }
                )
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            const reqQueue = await program.account.requestQueue.fetch(requestQueue);
            const headIndex = reqQueue.header.head;
            const order = reqQueue.items[headIndex];

            const [orderOwnerPda] = PublicKey.findProgramAddressSync(
                [Buffer.from("user"), order.owner.toBuffer()],
                program.programId
            );
            const [orderPositions] = PublicKey.findProgramAddressSync(
                [Buffer.from("user-position"), orderOwnerPda.toBuffer(), market.toBuffer()],
                program.programId
            );

            await program.methods
                .matchOrder({
                    marketSymbol,
                    userPubkey: order.owner,
                    orderId: order.orderId,
                    side: order.side,
                    orderType: order.orderType,
                    positionSize: new BN(1000_000000),
                    ts: new BN(Date.now() / 1000),
                })
                .accountsStrict({
                    offChainCranker: cranker.publicKey,
                    market,
                    longOrderbook,
                    shortOrderbook,
                    user: orderOwnerPda,
                    userPositions: orderPositions,
                    globalConfig,
                    requestQueue,
                    eventQueue,
                })
                .signers([cranker])
                .rpc();

            return order;
        };

        it("Should cancel a long limit order", async () => {
            const order = await placeAndRestLimitOrder(
                "long",
                new BN(100000_000000),
                new BN(100_000000),
                new BN(10)
            );

            const userBefore = await program.account.user.fetch(user1Pda);

            const cancelParams = {
                marketSymbol,
                orderId: order.orderId,
                side: { long: {} },
            };

            await program.methods
                .cancelOrder(cancelParams)
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

            const userAfter = await program.account.user.fetch(user1Pda);

            assert.isTrue(
                BigInt(userAfter.lockedBalance.toString()) <
                BigInt(userBefore.lockedBalance.toString()),
                "Locked balance should decrease"
            );

            assert.isTrue(
                BigInt(userAfter.balance.toString()) >
                BigInt(userBefore.balance.toString()),
                "Balance should increase"
            );

        });

        it("Should cancel a short limit order", async () => {
            const order = await placeAndRestLimitOrder(
                "short",
                new BN(100000_000000),
                new BN(200_000000),
                new BN(5)
            );

            const cancelParams = {
                marketSymbol,
                orderId: order.orderId,
                side: { short: {} },
            };

            const tx = await program.methods
                .cancelOrder(cancelParams)
                .accounts({
                    signer: user1.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user1])
                .rpc();

        });

        it("Should fail to cancel non-existent order", async () => {
            const nonExistentOrderId = new BN("999999999999999");

            const cancelParams = {
                marketSymbol,
                orderId: nonExistentOrderId,
                side: { long: {} },
            };

            try {
                await program.methods
                    .cancelOrder(cancelParams)
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed - order doesn't exist");
            } catch (error) {
                console.log("Correctly rejected non-existent order");
            }
        });

        it("Should fail to cancel someone else's order", async () => {
            const order = await placeAndRestLimitOrder(
                "long",
                new BN(100000_000000),
                new BN(100_000000),
                new BN(10)
            );

            const user2 = Keypair.generate();
            const airdropTx = await provider.connection.requestAirdrop(
                user2.publicKey,
                2 * anchor.web3.LAMPORTS_PER_SOL
            );
            await provider.connection.confirmTransaction(airdropTx);

            await program.methods
                .initializeUser("CancelAttacker")
                .accounts({
                    signer: user2.publicKey,
                    tokenMint: usdcMint,
                })
                .signers([user2])
                .rpc();

            const cancelParams = {
                marketSymbol,
                orderId: order.orderId,
                side: { long: {} },
            };

            try {
                await program.methods
                    .cancelOrder(cancelParams)
                    .accounts({
                        signer: user2.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user2])
                    .rpc();

                assert.fail("Should have failed - can't cancel someone else's order");
            } catch (error) {
                console.log("Correctly rejected unauthorized cancel");
            }
        });

        it("Should fail to cancel with wrong side", async () => {
            const order = await placeAndRestLimitOrder(
                "long",
                new BN(100000_000000),
                new BN(100_000000),
                new BN(10)
            );

            const cancelParams = {
                marketSymbol,
                orderId: order.orderId,
                side: { short: {} },
            };

            try {
                await program.methods
                    .cancelOrder(cancelParams)
                    .accounts({
                        signer: user1.publicKey,
                        tokenMint: usdcMint,
                    })
                    .signers([user1])
                    .rpc();

                assert.fail("Should have failed - wrong side");
            } catch (error) {
                console.log("Correctly rejected cancel with wrong side");
            }
        });
    });
});
