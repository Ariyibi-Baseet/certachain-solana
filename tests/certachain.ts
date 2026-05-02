import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Certachain } from "../target/types/certachain";
import { Keypair } from "@solana/web3.js";

describe("certachain", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.Certachain as Program<Certachain>;

  it("Issues a certificate", async () => {
    const certificateKeypair = Keypair.generate();

    await program.methods
      .issueCertificate(
        provider.wallet.publicKey,
        "BSc Chemistry",
        "University X",
        "2024-01-01"
      )
      .accounts({
        certificate: certificateKeypair.publicKey,
        issuer: provider.wallet.publicKey,
      })
      .signers([certificateKeypair])
      .rpc();

    const cert = await program.account.certificate.fetch(
      certificateKeypair.publicKey
    );

    console.log("Certificate:", {
      student: cert.student.toString(),
      course: cert.course,
      institution: cert.institution,
      issueDate: cert.issueDate,
      valid: cert.valid,
    });
  });
});