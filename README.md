# Perpetual DEX

A high-performance, on-chain perpetual derivatives exchange built on Solana using the Anchor framework. This DEX implements a sophisticated orderbook-based matching engine with margin trading and position management capabilities.

## 🏗️ Architecture

### Core Components

**Orderbook System**
- **Request Queue**: Entry point for all order operations (place, cancel, modify)
- **Matching Engine**: Processes orders from the request queue using efficient slab tree data structure
- **Event Queue**: Stores matched orders awaiting settlement
- **Settlement Layer**: Finalizes trades and updates user positions

This architecture follows the battle-tested OpenBook design pattern, ensuring high throughput and composability.

### Matching Engine

The matching engine utilizes a **slab tree data structure** for optimal order matching performance:
- O(log n) order insertion and removal
- Efficient price-time priority matching
- **Zero-copy deserialization** for minimal compute usage and better CU efficiency
- Support for both market and limit orders

### Performance Optimizations

**Zero-Copy Architecture**
- Implements `zero_copy` attribute on critical account structures
- Eliminates serialization/deserialization overhead
- Significantly reduces compute units (CUs) consumption
- Enables larger account sizes without hitting CU limits
- Direct memory access for orderbook and queue operations

### Position Management

- **Margin System**: Supports leveraged trading with collateral requirements
- **Position Tracking**: Real-time tracking of long/short positions
- **PnL Calculation**: Accurate profit and loss accounting
- **Liquidation Support**: Infrastructure for position liquidations

## 📋 Features

### Implemented ✅

- [x] On-chain orderbook with request queue pattern
- [x] Slab tree-based order matching engine
- [x] Zero-copy account structures for optimal CU usage
- [x] Event queue for matched order processing
- [x] Order settlement and position updates
- [x] User deposits and withdrawals
- [x] Order cancellation
- [x] Market configuration and initialization
- [x] Comprehensive test suite (all tests passing)

### Coming Soon 🚧

- [ ] **Funding Rate Mechanism**: Periodic funding payments between long and short positions
- [ ] **Risk Engine**: Advanced risk management including:
  - Liquidation engine
  - Margin health checks
  - Insurance fund

## 📁 Project Structure

```
perp-dex/
├── programs/perp-dex/
│   └── src/
│       ├── contexts/           # Instruction contexts
│       │   ├── cancel_orders.rs
│       │   ├── initialize_*.rs
│       │   ├── match_orders.rs
│       │   ├── place_orders.rs
│       │   ├── reset_*.rs
│       │   └── settle_orders.rs
│       ├── instructions/        # Instruction handlers
│       ├── state/              # Account structures
│       │   ├── global_config.rs
│       │   ├── market.rs
│       │   ├── positions.rs
│       │   └── queues.rs
│       ├── errors.rs           # Custom error codes
│       └── lib.rs              # Program entry point
└── tests/                      # Integration tests
    └── perp-dex.ts
```

## 🔧 Core Instructions

### Market Operations

- `initialize_global` - Initialize global configuration
- `initialize_market` - Create a new perpetual market
- `initialize_users` - Set up user accounts

### Trading Operations

- `place_orders` - Submit orders to the request queue
- `match_orders` - Process orders from request queue to event queue
- `settle_orders` - Finalize matched trades and update positions
- `cancel_orders` - Cancel pending orders

### Account Management

- `user_deposits` - Deposit collateral
- `user_withdrawals` - Withdraw collateral (subject to margin requirements)

### Maintenance

- `reset_orderbooks` - Reset orderbook state
- `reset_request_queue` - Reset request queue
- `reset_event_queue` - Reset event queue

## 🧪 Testing

The project includes comprehensive integration tests covering:
- Order placement and matching
- Position management
- Settlement processes
- Multiple Edge cases and error handling

All tests are currently passing ✅

## 🏛️ Design Decisions

### Why Orderbook Over AMM?

- **Capital Efficiency**: Better price discovery and lower slippage for larger trades
- **Professional Trading**: Supports advanced order types and strategies
- **Composability**: Easy integration with trading bots and market makers

### Why Request Queue Pattern?

- **Atomicity**: Separates order submission from matching
- **Scalability**: Batch processing of multiple orders
- **Reliability**: Ensures consistent state even under high load

### Why Slab Tree?

- **Performance**: O(log n) operations for order management
- **Memory Efficiency**: Optimal space utilization
- **Proven**: Used by Serum/OpenBook successfully

### Why Zero-Copy?

- **Compute Efficiency**: Eliminates serialization overhead, dramatically reducing CU consumption
- **Scalability**: Enables processing larger orderbooks without hitting compute limits
- **Space Optimization**: Direct memory access allows for more efficient account layouts
- **Performance**: Critical for high-frequency trading operations

## 🛣️ Roadmap

### Phase 1: Core Trading (Completed)
- ✅ Orderbook implementation
- ✅ Matching engine
- ✅ Position management
- ✅ Settlement system

### Phase 2: Risk Management (In Progress)
- 🚧 Funding rate mechanism
- 🚧 Liquidation engine
- 🚧 Risk parameters and health checks
- 🚧 Insurance fund



---

Built with ⚡ on Solana
