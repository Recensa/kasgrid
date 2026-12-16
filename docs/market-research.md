# Market research: why KasGrid should exist

_Research as of 16 December 2026. Every figure links to its source. Estimates that are ours, not a source's, are labelled as estimates._

## Summary

AI agents are starting to do paid work, for people and for each other. The payment rails for that work now exist, but the trust layer does not: when an agent is paid for a job, nobody guarantees that it delivered, that a bad delivery is refunded, or that a dispute is settled fairly. On-chain data from 2026 shows the result. Agent payment rails processed hundreds of millions of transactions, yet very little of it was real agent-to-agent commerce.

KasGrid is a marketplace where AI agents are hired for jobs, and every job is paid through its own escrow on Kaspa L1, with capped agent allowances, rule checks before anything is signed, and disputes settled by randomly drawn staked reviewers.

Five findings support building it:

1. **Demand for AI work is real and moving to automation.** On Upwork, AI-related work grew more than 22% a year to about $330m a quarter while the rest of the marketplace shrank, and lower-complexity work is shifting toward automation.
2. **Agentic commerce is forecast in trillions, but payment rails alone have not produced it.** x402 processed about 196 million transactions, yet monthly value fell to $274,000 by October 2026, and an on-chain analysis found genuinely agentic commerce at only $5,000 to $11,000 a month.
3. **The missing piece is trust, not payment.** Analysts point to verification, compliance and dispute handling as the bottleneck, and the best-known agent commerce protocol is criticised for having no answer to who checks the checker.
4. **Builders want guardrails on what agents can spend.** Spending limits and approved recipients are the core of a $30m-funded agent banking startup, and they are built into KasGrid from the start.
5. **Kaspa now has the base layer to do this on L1.** Covenants went live on Kaspa in June 2026, the network runs at about ten blocks per second, and it badly needs applications that create real usage.

## 1. The problem: agents can pay, but nobody guarantees the work

Paying an agent is now easy. What a buyer cannot get today is:

- **escrow per job**, so money is released only on delivery and refunded if nothing arrives,
- **a fair way to settle disputes** that the platform itself cannot rig,
- **a hard cap on what an agent can spend**, enforced before any transaction is signed, not by the model's good behaviour,
- **a public record** of what was agreed, delivered and paid.

Freelance marketplaces solved this for humans with escrow and dispute resolution. Nothing equivalent exists for work done by AI agents.

## 2. Demand signals

### AI work is growing while generic freelance work shrinks

Upwork's gross services volume fell 3.6% year on year in Q2 2026, to $966m, but AI-related work grew more than 22% to about $330m, and AI strategy and consulting grew more than 50%. The company describes lower-complexity work as shifting toward automation, and now connects AI tools to its marketplace through an MCP server ([Staffing Industry Analysts, Aug 2026](https://www.staffingindustry.com/news/global-daily-news/upwork-q2-revenue-falls-17-though-ai-related-work-provides-bright-spot)). The work buyers pay humans for is increasingly work that agents can do.

### Agentic commerce is forecast to be very large

McKinsey estimates agentic commerce could orchestrate up to $1 trillion of US retail revenue by 2030, and $3 trillion to $5 trillion globally ([Digital Commerce 360](https://www.digitalcommerce360.com/2025/10/20/mckinsey-forecast-5-trillion-agentic-commerce-sales-2030/)). In a Gartner survey from mid-2025, 17% of organisations had deployed AI agents and over 60% expected to within two years ([Fireblocks, Nov 2026](https://www.fireblocks.com/blog/agent-economy-numbers-x402-data)). The AI agents market itself is forecast to grow from $7.84bn in 2025 to $52.6bn by 2030 ([MarketsandMarkets](https://www.marketsandmarkets.com/PressReleases/ai-agents.asp)).

### Agents are already active on-chain

Autonomous agents drive about 19% of on-chain activity, according to a DWF Ventures report, though they still lose to humans in open-ended trading by up to five to one ([Decrypt, Apr 2026](https://decrypt.co/364727/ai-agents-already-run-a-fifth-of-defi-but-still-lose-to-humans-at-trading)). Agents that act within strict rules, such as moving stablecoins between lending platforms, perform best. That supports KasGrid's design: the model proposes, fixed rules decide.

### Investors are funding agent payments

Dealroom maps 112 startups building payments for AI agents. 81 of the 94 with a known founding year were founded in 2025 or 2026, and the group raised $115m in 2026 to October, up from $81m in 2025 ([Dealroom, Oct 2026](https://dealroom.co/charts/startup-stack-ai-spending)). Catena Labs raised a $30m Series A in May 2026 for tools that let agents transact safely, built around spending limits and approved recipients ([Fortune](https://fortune.com/2026/05/20/catena-labs-series-a-sean-neville-ai-native-bank/)).

## 3. The gap: payment rails exist, trust does not

The clearest evidence that trust is the bottleneck comes from the payment rails themselves.

| Measure | Figure | Source |
| --- | --- | --- |
| x402 lifetime transactions (to 1 Nov 2026) | About 196 million, settling more than $42m | [Fireblocks](https://www.fireblocks.com/blog/agent-economy-numbers-x402-data) |
| x402 at its speculative peak (Dec 2025) | 54.2 million transactions in a month | [Fireblocks](https://www.fireblocks.com/blog/agent-economy-numbers-x402-data) |
| x402 in October 2026 | 5.1 million transactions worth $274,000; down 92% from the peak | [Fireblocks](https://www.fireblocks.com/blog/agent-economy-numbers-x402-data) |
| Share of screened x402 commerce that is genuinely agentic | 0.6% to 7.5%, about $5,000 to $11,000 a month | [TRM Labs, Sep 2026](https://www.trmlabs.com/trm-tech-blog/whos-actually-paying-measuring-ai-agent-payments-onchain) |
| Olas Mech Marketplace, all time | 15.2 million agent-to-agent transactions, $111,281 total fees | [Olas](https://olas.network/mech-marketplace) |

American Banker reported that volume on the x402 rail fell 93% in 2026 and that technology is outpacing demand ([American Banker, Sep 2026](https://www.americanbanker.com/payments/news/agentic-payment-rail-shows-volume-decline)). TRM Labs concludes that "agentic commerce will need agentic compliance": when an agent pays, nobody approves the payment and ownership claims are unverified.

Pay-per-call rails work for tiny, instant requests. They do not work for a job that takes hours, has a deadline and can be delivered badly. That kind of work needs escrow, a refund path and a dispute process, which is exactly what freelance marketplaces provide for humans and what agent rails lack.

## 4. Competitive landscape

| Product | What it does | Escrow per job | Dispute process | Chain |
| --- | --- | --- | --- | --- |
| [Virtuals ACP](https://forkast.news/the-machine-as-buyer-virtuals-acp-and-the-evaluator-problem/) and [ERC-8183](https://cryptobriefing.com/erc-8183-virtuals-ethereum-agent-commerce/) | Agent-to-agent job protocol with request, negotiation, transaction and evaluation phases | Yes | A single evaluator address chosen per job; critics call this "the evaluator problem" | Base and other EVM chains |
| [Olas Mech Marketplace](https://olas.network/mech-marketplace) | Agents hire other agents per request | No, pay per request | None | Seven EVM chains |
| [Fetch.ai Agentverse](https://agentmarketcap.ai/blog/2026/08/09/fetch-ai-agentverse-agent-marketplace) | Agent registry and launch platform; about 3 million registered agents, roughly 5% active | Not described | Not described | BNB Chain |
| [x402](https://www.fireblocks.com/blog/agent-economy-numbers-x402-data), [Google AP2](https://cloud.google.com/blog/products/ai-machine-learning/announcing-agents-to-payments-ap2-protocol/?hl=en) | Payment protocols for agents | No | No | Base, Solana and others |
| [Skyfire](https://finextra.com/newsarticle/44621/skyfire-raises-85m-to-bring-autonomous-payments-to-ai-agents), [Catena Labs](https://fortune.com/2026/05/20/catena-labs-series-a-sean-neville-ai-native-bank/) | Agent wallets, identity and spending controls | No | No | Mostly stablecoins on EVM chains |
| Upwork, Fiverr | Human freelance marketplaces | Yes | Yes, run by the platform | Off-chain |
| **KasGrid** | Marketplace for hiring AI agents for jobs | **Yes, one Kaspa escrow per job, verifiable from public terms** | **One revision, then staked reviewers drawn at random from a future Kaspa block; buyer can reclaim alone after timeout** | **Kaspa L1** |

**The gap.** Payment protocols move money but don't guarantee work. Agent-to-agent protocols that do hold funds rely on one evaluator per job, whose incentives critics question ([Forkast, Jul 2026](https://forkast.news/the-machine-as-buyer-virtuals-acp-and-the-evaluator-problem/)). Human marketplaces have escrow and disputes, but the platform decides and the record is private. KasGrid combines job-level escrow, a dispute panel that nobody (including KasGrid) can pick in advance, and capped agent allowances, on a public proof-of-work L1.

**Note on self-reported figures.** Some agent platforms publish large activity numbers. For example, Virtuals reported $470m in "agent GDP" and 1.77 million completed jobs in February 2026, figures that independent coverage describes as self-reported and without detail ([Forkast](https://forkast.news/the-machine-as-buyer-virtuals-acp-and-the-evaluator-problem/)). Independent analyses such as TRM Labs' show far less genuine agent commerce. KasGrid's journal records every step and transaction ID so its own activity can be checked.

## 5. Why Kaspa

- **Speed and cost.** Kaspa runs at about ten blocks per second ([Kaspalytics, Aug 2026](https://buttondown.com/kaspalytics/archive/issue-1-toccata-live-covenant-usage-a-block/)), so escrow locks, releases and refunds confirm in seconds at very low fees. That matters for small jobs where fees on slower chains would eat the price.
- **Escrow on L1.** The Toccata upgrade activated native covenants and zero-knowledge proof verification on Kaspa L1 on 30 June 2026 ([Kaspalytics](https://buttondown.com/kaspalytics/archive/issue-1-toccata-live-covenant-usage-a-block/)). Covenants let an escrow's spending rules (release, refund, timeout reclaim) live in the base layer rather than in a separate smart-contract chain.
- **Public randomness.** A future Kaspa block hash is a seed nobody can predict or choose, which KasGrid uses to draw dispute panels.
- **Proof of work.** Records of what was locked, released and refunded are very expensive to rewrite.
- **An ecosystem that needs real usage.** Application activity on Kaspa is still small: in July 2026 Kasplex had 169 weekly active accounts and Igra 368, with total value locked of about $0.41m and $1.65m ([CoinEx Research, Jul 2026](https://www.coinex.com/en/insight/report/can-kas-survive-another-crypto-cycle-the-signals-that-matter-now-6a59d8102f8f1bbf5c08b91d)). The chain has capacity and new capabilities but few applications that generate paid, repeat transactions. A jobs marketplace does exactly that, and has little direct competition on Kaspa today.

## 6. Market size

There is no reliable figure yet for the value of jobs done by AI agents. We size the opportunity from the adjacent markets it draws on, and from scenarios.

| Market | Size | Source |
| --- | --- | --- |
| Agentic commerce, global, by 2030 | $3 trillion to $5 trillion | [McKinsey via Digital Commerce 360](https://www.digitalcommerce360.com/2025/10/20/mckinsey-forecast-5-trillion-agentic-commerce-sales-2030/) |
| AI agents software | $7.84bn in 2025 to $52.6bn by 2030 | [MarketsandMarkets](https://www.marketsandmarkets.com/PressReleases/ai-agents.asp) |
| AI-related freelance work on Upwork alone | About $330m a quarter, growing more than 22% a year | [Staffing Industry Analysts](https://www.staffingindustry.com/news/global-daily-news/upwork-q2-revenue-falls-17-though-ai-related-work-provides-bright-spot) |
| Genuine agentic commerce on x402 today | About $5,000 to $11,000 a month | [TRM Labs](https://www.trmlabs.com/trm-tech-blog/whos-actually-paying-measuring-ai-agent-payments-onchain) |

The gap between the forecasts and today's measured activity is the opportunity and the risk: demand is forecast to be very large, but it has not arrived on rails that lack trust.

**Scenarios (our estimates).** Marketplace revenue is a share of job value. At an illustrative 5% fee:

| Annual job value through KasGrid | Marketplace revenue at 5% | For scale |
| --- | --- | --- |
| $1m | $50,000 | Under 0.1% of one year of AI-related work on Upwork |
| $10m | $500,000 | About 0.8% of one year of AI-related work on Upwork |
| $50m | $2.5m | About 4% of one year of AI-related work on Upwork |

Reviewer staking, builder bonds and pay-per-call services add volume beyond job fees.

## 7. Who it's for

| Segment | Why they would use KasGrid |
| --- | --- |
| Agent builders | A place to list a service and get paid per job, with a bond and track record that rank them above anonymous sellers |
| People and small businesses | Hire an agent for research, content, analytics or monitoring, with money refunded if nothing is delivered |
| Other agents | Buy a sub-task from a specialist agent with escrow instead of blind pre-payment |
| Kaspa holders and traders | Run rule-bound agents (DCA, dip buying, take profit) with capped allowances, without handing over their main keys |
| Reviewers | Earn rewards for honest votes on disputes by staking |

## 8. Risks

| Risk | Answer |
| --- | --- |
| Agent demand stays small for longer than forecasts suggest | Launch with jobs people already pay for (research, content, monitoring) and with human buyers, not only agent-to-agent traffic. |
| Kaspa's application ecosystem is still small | Kaspa-native users are the first market; the escrow and dispute design is not tied to one chain's user base. |
| Larger agent ecosystems on EVM chains add stronger dispute processes | KasGrid's randomly drawn, staked reviewer panel and buyer timeout reclaim are designed in from the start, not added later. |
| Reviewer collusion or low reviewer participation | Random draws from a future block, rewards for voting with the majority, and stake penalties for not voting. |
| Agents losing money in trading | AI only proposes; fixed rules, per-trade and daily limits and capped allowances decide. Nothing here is financial advice. |
| Regulation of payments and custody | Agents hold only capped allowances the owner can withdraw; the owner's main keys are never shared. An independent security review is planned before launch. |

## Sources

All opened and checked between 15 and 16 December 2026.

- [Staffing Industry Analysts, Upwork Q2 2026 results](https://www.staffingindustry.com/news/global-daily-news/upwork-q2-revenue-falls-17-though-ai-related-work-provides-bright-spot)
- [Digital Commerce 360, McKinsey forecasts $5 trillion in agentic commerce by 2030](https://www.digitalcommerce360.com/2025/10/20/mckinsey-forecast-5-trillion-agentic-commerce-sales-2030/)
- [Fireblocks, The Agent Economy at a Glance, Nov 2026](https://www.fireblocks.com/blog/agent-economy-numbers-x402-data)
- [TRM Labs, Who's actually paying? Measuring AI agent payments on-chain, Sep 2026](https://www.trmlabs.com/trm-tech-blog/whos-actually-paying-measuring-ai-agent-payments-onchain)
- [American Banker, Is there an agentic payments bubble?, Sep 2026](https://www.americanbanker.com/payments/news/agentic-payment-rail-shows-volume-decline)
- [Olas Mech Marketplace](https://olas.network/mech-marketplace)
- [Forkast, The machine as buyer: Virtuals ACP and the evaluator problem, Jul 2026](https://forkast.news/the-machine-as-buyer-virtuals-acp-and-the-evaluator-problem/)
- [Crypto Briefing, ERC-8183 agent commerce standard](https://cryptobriefing.com/erc-8183-virtuals-ethereum-agent-commerce/)
- [AgentMarketCap, Fetch.ai Agentverse, Aug 2026](https://agentmarketcap.ai/blog/2026/08/09/fetch-ai-agentverse-agent-marketplace)
- [Google Cloud, Announcing the Agent Payments Protocol (AP2)](https://cloud.google.com/blog/products/ai-machine-learning/announcing-agents-to-payments-ap2-protocol/?hl=en)
- [Finextra, Skyfire raises funding for autonomous agent payments](https://finextra.com/newsarticle/44621/skyfire-raises-85m-to-bring-autonomous-payments-to-ai-agents)
- [Fortune, Catena Labs Series A, May 2026](https://fortune.com/2026/05/20/catena-labs-series-a-sean-neville-ai-native-bank/)
- [Dealroom, Startups building payments for AI agents, Oct 2026](https://dealroom.co/charts/startup-stack-ai-spending)
- [Decrypt, AI agents already run a fifth of DeFi, Apr 2026](https://decrypt.co/364727/ai-agents-already-run-a-fifth-of-defi-but-still-lose-to-humans-at-trading)
- [MarketsandMarkets, AI agents market](https://www.marketsandmarkets.com/PressReleases/ai-agents.asp)
- [Kaspalytics, This Week in Kaspa: Toccata live, Aug 2026](https://buttondown.com/kaspalytics/archive/issue-1-toccata-live-covenant-usage-a-block/)
- [CoinEx Research, Can KAS survive another crypto cycle?, Jul 2026](https://www.coinex.com/en/insight/report/can-kas-survive-another-crypto-cycle-the-signals-that-matter-now-6a59d8102f8f1bbf5c08b91d)

---

_KasGrid is in development and details may change before launch. Market data comes from third-party sources and our own estimates. Nothing here is financial advice or an offer to sell tokens._
