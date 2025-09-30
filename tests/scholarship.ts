import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Scholarship } from "../target/types/scholarship";
import { 
  PublicKey, 
  Keypair, 
  SystemProgram, 
  SYSVAR_RENT_PUBKEY 
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createMint,
  mintTo,
  getAssociatedTokenAddress,
  createAssociatedTokenAccount,
} from "@solana/spl-token";
import { expect } from "chai";

describe("scholarship", () => {
  // Configure the client to use the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.scholarship as Program<Scholarship>;
  
  // Test accounts
  let lecturer: Keypair;
  let student: Keypair;
  let mint: PublicKey;
  let lecturerTokenAccount: PublicKey;
  let studentTokenAccount: PublicKey;
  let scholarship: PublicKey;
  let scholarshipVault: PublicKey;
  let globalState: PublicKey;
  
  const scholarshipSeed = new anchor.BN(12345);
  const scholarshipAmount = new anchor.BN(1000000); // 1 token with 6 decimals
  const requestAmount = new anchor.BN(500000); // 0.5 token
  const scholarshipPurpose = "Computer Science Education";
  const requestReason = "Need funds for textbooks";
  const lecturerResponse = "Approved based on academic merit";

  before(async () => {
    // Initialize test accounts
    lecturer = Keypair.generate();
    student = Keypair.generate();
    
    // Fund accounts
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(lecturer.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL)
    );
    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(student.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL)
    );
    
    // Create mint
    mint = await createMint(
      provider.connection,
      lecturer,
      lecturer.publicKey,
      null,
      6 // decimals
    );
    
    // Get associated token accounts
    lecturerTokenAccount = await getAssociatedTokenAddress(
      mint,
      lecturer.publicKey
    );
    
    studentTokenAccount = await getAssociatedTokenAddress(
      mint,
      student.publicKey
    );
    
    // Create the lecturer's associated token account
    await createAssociatedTokenAccount(
      provider.connection,
      lecturer,
      mint,
      lecturer.publicKey
    );
    
    // Create and mint tokens to lecturer
    await mintTo(
      provider.connection,
      lecturer,
      mint,
      lecturerTokenAccount,
      lecturer,
      scholarshipAmount.toNumber()
    );
    
    // Derive PDAs
    [scholarship] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("scholarship"),
        lecturer.publicKey.toBuffer(),
        scholarshipSeed.toBuffer("le", 8)
      ],
      program.programId
    );
    
    [scholarshipVault] = PublicKey.findProgramAddressSync(
      [
        scholarship.toBuffer(),
        TOKEN_PROGRAM_ID.toBuffer(),
        mint.toBuffer()
      ],
      ASSOCIATED_TOKEN_PROGRAM_ID
    );
    
    [globalState] = PublicKey.findProgramAddressSync(
      [Buffer.from("global-scholarship-state")],
      program.programId
    );
  });

  describe("createScholarshipPool", () => {
    it("should create a new scholarship pool successfully", async () => {
      const tx = await program.methods
        .createScholarshipPool(scholarshipSeed, scholarshipAmount, scholarshipPurpose)
        .accountsPartial({
          lecturer: lecturer.publicKey,
          mint,
          lecturerTokenAccount,
          scholarship,
          scholarshipVault,
          globalState,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .signers([lecturer])
        .rpc();

      console.log("Create scholarship pool tx:", tx);

      // Fetch and verify scholarship account
      const scholarshipAccount = await program.account.scholarship.fetch(scholarship);
      expect(scholarshipAccount.seed.toString()).to.equal(scholarshipSeed.toString());
      expect(scholarshipAccount.lecturer.toString()).to.equal(lecturer.publicKey.toString());
      expect(scholarshipAccount.mint.toString()).to.equal(mint.toString());
      expect(scholarshipAccount.totalAmount.toString()).to.equal(scholarshipAmount.toString());
      expect(scholarshipAccount.availableAmount.toString()).to.equal(scholarshipAmount.toString());
      expect(scholarshipAccount.scholarshipPurpose).to.equal(scholarshipPurpose);
      expect(scholarshipAccount.scholarshipRequests).to.have.length(0);

      // Verify global state was initialized/updated
      const globalStateAccount = await program.account.globalScholarshipState.fetch(globalState);
      expect(globalStateAccount.totalScholarshipsCreated.toString()).to.equal("1");
    });

    it("should fail with empty purpose", async () => {
      const newSeed = new anchor.BN(12346);
      const [newScholarship] = PublicKey.findProgramAddressSync(
        [
          Buffer.from("scholarship"),
          lecturer.publicKey.toBuffer(),
          newSeed.toBuffer("le", 8)
        ],
        program.programId
      );

      const [newScholarshipVault] = PublicKey.findProgramAddressSync(
        [
          newScholarship.toBuffer(),
          TOKEN_PROGRAM_ID.toBuffer(),
          mint.toBuffer()
        ],
        ASSOCIATED_TOKEN_PROGRAM_ID
      );

      try {
        await program.methods
          .createScholarshipPool(newSeed, scholarshipAmount, "")
          .accountsPartial({
            lecturer: lecturer.publicKey,
            mint,
            lecturerTokenAccount,
            scholarship: newScholarship,
            scholarshipVault: newScholarshipVault,
            globalState,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          })
          .signers([lecturer])
          .rpc();
        
        expect.fail("Should have failed with empty purpose");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("emptyPurpose");
      }
    });

    it("should fail with invalid amount", async () => {
      const newSeed = new anchor.BN(12347);
      const [newScholarship] = PublicKey.findProgramAddressSync(
        [
          Buffer.from("scholarship"),
          lecturer.publicKey.toBuffer(),
          newSeed.toBuffer("le", 8)
        ],
        program.programId
      );

      const [newScholarshipVault] = PublicKey.findProgramAddressSync(
        [
          newScholarship.toBuffer(),
          TOKEN_PROGRAM_ID.toBuffer(),
          mint.toBuffer()
        ],
        ASSOCIATED_TOKEN_PROGRAM_ID
      );

      try {
        await program.methods
          .createScholarshipPool(newSeed, new anchor.BN(0), scholarshipPurpose)
          .accountsPartial({
            lecturer: lecturer.publicKey,
            mint,
            lecturerTokenAccount,
            scholarship: newScholarship,
            scholarshipVault: newScholarshipVault,
            globalState,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          })
          .signers([lecturer])
          .rpc();
        
        expect.fail("Should have failed with invalid amount");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("invalidAmount");
      }
    });
  });

  describe("requestScholarship", () => {
    it("should create a scholarship request successfully", async () => {
      const tx = await program.methods
        .requestScholarship(requestAmount, requestReason)
        .accountsPartial({
          student: student.publicKey,
          lecturer: lecturer.publicKey,
          scholarship,
          mint,
          studentTokenAccount,
          scholarshipVault,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .signers([student])
        .rpc();

      console.log("Request scholarship tx:", tx);

      // Verify request was added
      const scholarshipAccount = await program.account.scholarship.fetch(scholarship);
      expect(scholarshipAccount.scholarshipRequests).to.have.length(1);
      
      const request = scholarshipAccount.scholarshipRequests[0];
      expect(request.student.toString()).to.equal(student.publicKey.toString());
      expect(request.amount.toString()).to.equal(requestAmount.toString());
      expect(request.scholarshipReason).to.equal(requestReason);
      expect(request.status).to.equal(0); // Pending status
    });

    it("should fail when student already has pending request", async () => {
      try {
        await program.methods
          .requestScholarship(requestAmount, requestReason)
          .accountsPartial({
            student: student.publicKey,
            lecturer: lecturer.publicKey,
            scholarship,
            mint,
            studentTokenAccount,
            scholarshipVault,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          })
          .signers([student])
          .rpc();
        
        expect.fail("Should have failed with pending request exists");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("pendingRequestExists");
      }
    });

    it("should fail with empty reason", async () => {
      const newStudent = Keypair.generate();
      await provider.connection.confirmTransaction(
        await provider.connection.requestAirdrop(newStudent.publicKey, anchor.web3.LAMPORTS_PER_SOL)
      );

      const newStudentTokenAccount = await getAssociatedTokenAddress(mint, newStudent.publicKey);

      try {
        await program.methods
          .requestScholarship(requestAmount, "")
          .accountsPartial({
            student: newStudent.publicKey,
            lecturer: lecturer.publicKey,
            scholarship,
            mint,
            studentTokenAccount: newStudentTokenAccount,
            scholarshipVault,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          })
          .signers([newStudent])
          .rpc();
        
        expect.fail("Should have failed with empty reason");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("emptyReason");
      }
    });
  });

  describe("approveScholarship", () => {
    it("should approve a scholarship request successfully", async () => {
      const requestIndex = 0;
      
      const tx = await program.methods
        .approveScholarship(requestIndex, lecturerResponse)
        .accountsPartial({
          lecturer: lecturer.publicKey,
          student: student.publicKey,
          scholarship,
          mint,
          scholarshipVault,
          studentTokenAccount,
          globalState,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .signers([lecturer])
        .rpc();

      console.log("Approve scholarship tx:", tx);

      // Verify request status was updated
      const scholarshipAccount = await program.account.scholarship.fetch(scholarship);
      const request = scholarshipAccount.scholarshipRequests[requestIndex];
      expect(request.status).to.equal(1); // Approved status
      expect(request.lecturerResponse).to.equal(lecturerResponse);
      
      // Verify available amount was reduced
      expect(scholarshipAccount.availableAmount.toString()).to.equal(
        scholarshipAmount.sub(requestAmount).toString()
      );

      // Verify global state was updated
      const globalStateAccount = await program.account.globalScholarshipState.fetch(globalState);
      expect(globalStateAccount.totalRequestsApproved.toString()).to.equal("1");
      expect(globalStateAccount.totalVolumeDisbursed.toString()).to.equal(requestAmount.toString());
    });

    it("should fail with unauthorized lecturer", async () => {
      const unauthorizedLecturer = Keypair.generate();
      await provider.connection.confirmTransaction(
        await provider.connection.requestAirdrop(unauthorizedLecturer.publicKey, anchor.web3.LAMPORTS_PER_SOL)
      );

      try {
        await program.methods
          .approveScholarship(0, lecturerResponse)
          .accountsPartial({
            lecturer: unauthorizedLecturer.publicKey,
            student: student.publicKey,
            scholarship,
            mint,
            scholarshipVault,
            studentTokenAccount,
            globalState,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          })
          .signers([unauthorizedLecturer])
          .rpc();
        
        expect.fail("Should have failed with unauthorized access");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("unauthorized");
      }
    });

    it("should fail with empty response", async () => {
      // Create another request first
      const newStudent = Keypair.generate();
      await provider.connection.confirmTransaction(
        await provider.connection.requestAirdrop(newStudent.publicKey, anchor.web3.LAMPORTS_PER_SOL)
      );

      const newStudentTokenAccount = await getAssociatedTokenAddress(mint, newStudent.publicKey);

      await program.methods
        .requestScholarship(requestAmount, "Another request for supplies")
        .accountsPartial({
          student: newStudent.publicKey,
          lecturer: lecturer.publicKey,
          scholarship,
          mint,
          studentTokenAccount: newStudentTokenAccount,
          scholarshipVault,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .signers([newStudent])
        .rpc();

      try {
        await program.methods
          .approveScholarship(1, "") // Empty response
          .accountsPartial({
            lecturer: lecturer.publicKey,
            student: newStudent.publicKey,
            scholarship,
            mint,
            scholarshipVault,
            studentTokenAccount: newStudentTokenAccount,
            globalState,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          })
          .signers([lecturer])
          .rpc();
        
        expect.fail("Should have failed with empty response");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("emptyResponse");
      }
    });
  });

  describe("rejectScholarship", () => {
    it("should reject a scholarship request successfully", async () => {
      const requestIndex = 1; // The second request we created
      const rejectionResponse = "Insufficient academic standing";
      
      const tx = await program.methods
        .rejectScholarship(requestIndex, rejectionResponse)
        .accounts({
          lecturer: lecturer.publicKey,
          scholarship,
          globalState,
        })
        .signers([lecturer])
        .rpc();

      console.log("Reject scholarship tx:", tx);

      // Verify request status was updated
      const scholarshipAccount = await program.account.scholarship.fetch(scholarship);
      const request = scholarshipAccount.scholarshipRequests[requestIndex];
      expect(request.status).to.equal(2); // Rejected status
      expect(request.lecturerResponse).to.equal(rejectionResponse);

      // Verify global state was updated
      const globalStateAccount = await program.account.globalScholarshipState.fetch(globalState);
      expect(globalStateAccount.totalRequestsRejected.toString()).to.equal("1");
    });

    it("should fail with invalid request index", async () => {
      try {
        await program.methods
          .rejectScholarship(99, "Invalid index test") // Invalid index
          .accounts({
            lecturer: lecturer.publicKey,
            scholarship,
            globalState,
          })
          .signers([lecturer])
          .rpc();
        
        expect.fail("Should have failed with invalid request index");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("invalidRequestIndex");
      }
    });

    it("should fail when request is not pending", async () => {
      try {
        await program.methods
          .rejectScholarship(0, "Already processed") // This request was already approved
          .accounts({
            lecturer: lecturer.publicKey,
            scholarship,
            globalState,
          })
          .signers([lecturer])
          .rpc();
        
        expect.fail("Should have failed with request not pending");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("requestNotPending");
      }
    });
  });

  describe("Error cases", () => {
    it("should fail when insufficient funds in pool", async () => {
      // Try to request more than available
      const excessiveAmount = new anchor.BN(2000000); // More than remaining in pool
      const excessiveStudent = Keypair.generate();
      
      await provider.connection.confirmTransaction(
        await provider.connection.requestAirdrop(excessiveStudent.publicKey, anchor.web3.LAMPORTS_PER_SOL)
      );

      const excessiveStudentTokenAccount = await getAssociatedTokenAddress(mint, excessiveStudent.publicKey);

      await program.methods
        .requestScholarship(excessiveAmount, "Large request for equipment")
        .accountsPartial({
          student: excessiveStudent.publicKey,
          lecturer: lecturer.publicKey,
          scholarship,
          mint,
          studentTokenAccount: excessiveStudentTokenAccount,
          scholarshipVault,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        })
        .signers([excessiveStudent])
        .rpc();

      try {
        await program.methods
          .approveScholarship(2, "Insufficient funds test")
          .accountsPartial({
            lecturer: lecturer.publicKey,
            student: excessiveStudent.publicKey,
            scholarship,
            mint,
            scholarshipVault,
            studentTokenAccount: excessiveStudentTokenAccount,
            globalState,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          })
          .signers([lecturer])
          .rpc();
        
        expect.fail("Should have failed with insufficient funds");
      } catch (error: any) {
        expect(error.error.errorCode.code).to.equal("insufficientFunds");
      }
    });
  });

  describe("Final state verification", () => {
    it("should have correct final global state", async () => {
      const globalStateAccount = await program.account.globalScholarshipState.fetch(globalState);
      
      expect(globalStateAccount.totalScholarshipsCreated.toString()).to.equal("1");
      expect(globalStateAccount.totalRequestsApproved.toString()).to.equal("1");
      expect(globalStateAccount.totalRequestsRejected.toString()).to.equal("1");
      expect(globalStateAccount.totalVolumeDisbursed.toString()).to.equal(requestAmount.toString());
    });

    it("should have correct final scholarship state", async () => {
      const scholarshipAccount = await program.account.scholarship.fetch(scholarship);
      
      expect(scholarshipAccount.totalAmount.toString()).to.equal(scholarshipAmount.toString());
      expect(scholarshipAccount.availableAmount.toString()).to.equal(
        scholarshipAmount.sub(requestAmount).toString()
      );
      expect(scholarshipAccount.scholarshipRequests).to.have.length(3);
    });
  });
});