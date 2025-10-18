# ⚽ Football Scouting Tool

A comprehensive football player scouting and evaluation application built on the Calimero network. This tool provides professional-grade player analysis, evaluation algorithms, and market value predictions for football scouts, managers, and analysts.

## 🎯 Features

### Player Management
- **Add Players**: Comprehensive player profiles with detailed statistics
- **Player Search**: Search by name, team, league, or position
- **Position Filtering**: Filter players by specific positions (GK, CB, FB, WB, DM, CM, AM, W, SS, ST)
- **Player Removal**: Remove players from the database

### Professional Evaluation System
- **Current Performance Analysis**: Position-specific metrics evaluation (0-100 scale)
- **Potential Assessment**: Age-based potential calculation with growth curve analysis
- **Tactical Compatibility**: System-specific compatibility scoring
- **Market Value Prediction**: Current and 3-year projected market values in EUR
- **League Compatibility**: Serie A, Serie B, and Serie C compatibility percentages

### Advanced Analytics
- **Strengths & Weaknesses Analysis**: Automated identification of player strengths and areas for improvement
- **Optimal Role Determination**: AI-powered role recommendation based on performance data
- **Ideal Context Analysis**: Tactical system recommendations for optimal player utilization
- **Growth Curve Tracking**: Development stage classification (In sviluppo, Consolidamento, Maturità, Declino)

## 🏗️ Technical Architecture

### Backend (Rust + WASM)
- **Calimero SDK**: Built on Calimero's decentralized infrastructure
- **Player Data Structures**: Comprehensive player profiles with detailed statistics
- **Evaluation Algorithms**: Professional-grade player assessment algorithms
- **Market Value Calculation**: Sophisticated valuation models based on performance and age
- **Position-Specific Metrics**: Tailored evaluation criteria for each playing position

### Frontend (React + TypeScript)
- **Modern UI**: Clean, professional interface built with Calimero UI components
- **Real-time Updates**: Live data synchronization with the backend
- **Interactive Tables**: Sortable, filterable player tables with progress indicators
- **Responsive Design**: Mobile-friendly interface for on-the-go scouting
- **Visual Analytics**: Progress bars, badges, and color-coded position indicators

## 🚀 Quick Start

### Prerequisites
- Node.js (v18 or higher)
- Rust (latest stable)
- npm or pnpm

### Installation

1. **Clone and Install Dependencies**
   ```bash
   git clone <repository-url>
   cd football-scouting-tool
   npm install --legacy-peer-deps
   ```

2. **Build Backend**
   ```bash
   npm run logic:build
   ```

3. **Generate Frontend Client**
   ```bash
   npm run app:generate-client
   ```

4. **Bootstrap Network (Optional)**
   ```bash
   npm run network:bootstrap
   ```

5. **Start Development Server**
   ```bash
   npm run app:dev
   ```

## 📊 Player Evaluation Methodology

### Performance Metrics by Position

#### Goalkeepers (GK)
- Pass Accuracy (30%)
- Duel Win Rate (40%)
- Aerial Duels Won (30%)

#### Defenders (CB, FB, WB)
- Pass Accuracy (25%)
- Duel Win Rate (30%)
- Tackles per Game (20%)
- Interceptions per Game (15%)
- Aerial Duels Won (10%)

#### Midfielders (DM, CM, AM)
- Pass Accuracy (30%)
- Key Passes per Game (25%)
- Progressive Passes per Game (20%)
- Tackles per Game (15%)
- Interceptions per Game (10%)

#### Forwards (W, SS, ST)
- Goals (30%)
- Assists (25%)
- Shots per Game (20%)
- Dribble Success Rate (15%)
- Key Passes per Game (10%)

### Potential Calculation
- **Age Factor**: Higher potential for younger players (16-23 years)
- **Performance Factor**: Current performance level consideration
- **Growth Curve**: Development stage assessment

### Market Value Estimation
- **Base Value**: Performance-based calculation (max €50M current, €100M projected)
- **Age Multiplier**: Premium for younger players with high potential
- **Position Premium**: Market-specific position valuations

## 🎮 Usage Guide

### Adding Players
1. Click "Add Player" button
2. Fill in basic information (name, age, position, team, league, nationality)
3. Submit to add player to the database

### Evaluating Players
1. Find the player in the table
2. Click "Evaluate" button
3. System automatically calculates:
   - Current performance score
   - Potential rating
   - Market values
   - Strengths and weaknesses
   - League compatibility

### Searching and Filtering
- Use the search bar to find players by name, team, or league
- Select position filter to view specific positions
- Results update in real-time

## 🔧 Configuration

### Application ID
After running the bootstrap process, update the application ID in `app/src/App.tsx`:

```typescript
const [clientAppId] = useState<string>(
  'YOUR_APPLICATION_ID_HERE',
);
```

### Custom Evaluation Criteria
Modify evaluation algorithms in `logic/src/lib.rs`:
- Adjust position-specific metric weights
- Update market value calculation formulas
- Customize league compatibility thresholds

## 📈 Sample Data

The application comes with sample players pre-loaded:
- **Marco Rossi**: 22-year-old central midfielder (Juventus)
- **Alessandro Bianchi**: 19-year-old striker (AC Milan)
- **Giuseppe Verdi**: 28-year-old goalkeeper (Inter Milan)

## 🛠️ Development

### Project Structure
```
football-scouting-tool/
├── app/                    # React frontend
│   ├── src/
│   │   ├── api/           # Generated ABI client
│   │   ├── pages/         # React components
│   │   └── ...
├── logic/                 # Rust backend
│   ├── src/lib.rs        # Main application logic
│   └── ...
├── workflows/             # Merobox bootstrap workflows
└── package.json          # Project configuration
```

### Key Scripts
- `npm run logic:build`: Build WASM + ABI
- `npm run app:generate-client`: Generate typed client from ABI
- `npm run app:dev`: Run frontend development server
- `npm run network:bootstrap`: Bootstrap Merobox workflow

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🙏 Acknowledgments

- Built on the Calimero network infrastructure
- Uses Calimero UI components for the frontend
- Inspired by professional football scouting methodologies
- Evaluation algorithms based on modern football analytics

---

**Note**: This is a demonstration application showcasing the capabilities of the Calimero network for building decentralized applications with complex business logic and professional-grade user interfaces.