use puzzlesmith::{
    board::{Board, Color, PieceKind::*},
    game::{Status, after, in_check, legal_moves, status},
    mate::unique_line,
    movegen::pseudo_legal_moves,
};

fn perft(b: &Board, depth: u8) -> usize {
    if depth == 0 {
        return 1;
    }
    legal_moves(b)
        .into_iter()
        .map(|m| perft(&after(b, m), depth - 1))
        .sum()
}
#[test]
fn reference_move_counts() {
    let start = Board::starting();
    for (d, n) in [1, 20, 400, 8902, 197281].into_iter().enumerate() {
        assert_eq!(perft(&start, d as u8), n)
    }
    let kiwipete =
        Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
            .unwrap();
    assert_eq!(perft(&kiwipete, 3), 97862);
}
#[test]
fn central_piece_mobility() {
    for (kind, count) in [
        (Pawn, 1),
        (Knight, 8),
        (Bishop, 13),
        (Rook, 14),
        (Queen, 27),
        (King, 8),
    ] {
        let mut b = Board::from_fen("8/8/8/8/8/8/8/8 w").unwrap();
        b.squares[27] = Some(puzzlesmith::board::Piece {
            kind,
            color: Color::White,
        });
        assert_eq!(pseudo_legal_moves(&b).len(), count);
    }
}
fn has(b: &Board, m: &str) -> bool {
    legal_moves(b).iter().any(|x| x.to_string() == m)
}
#[test]
fn pins_and_king_safety() {
    let b = Board::from_fen("4r2k/8/8/8/8/8/4R3/4K3 w").unwrap();
    assert!(!has(&b, "e2f2"));
    assert!(has(&b, "e2e8"));
    let b = Board::from_fen("7k/8/8/8/8/4r3/8/4K3 w").unwrap();
    assert!(!has(&b, "e1e2"));
}
#[test]
fn en_passant_castling_and_promotion() {
    let ep = "k7/8/8/4KPpr/8/8/8/8 w - g6 0 23";
    let b = Board::from_fen(ep).unwrap();
    assert_eq!(b.fen(), ep);
    assert!(!has(&b, "f5g6"));
    let b = Board::from_fen("k4r2/8/8/8/8/8/8/R3K2R w KQ - 0 1").unwrap();
    assert!(has(&b, "e1c1"));
    assert!(!has(&b, "e1g1"));
    let b = Board::from_fen("7k/P7/8/8/8/8/8/K7 w").unwrap();
    for p in ["q", "r", "b", "n"] {
        assert!(has(&b, &format!("a7a8{p}")))
    }
}
#[test]
fn terminal_positions_and_ambiguous_mates() {
    for (fen, expected) in [
        ("7k/6Q1/5K2/8/8/8/8/8 b", Status::Checkmate),
        ("7k/5Q2/6K1/8/8/8/8/8 b", Status::Stalemate),
    ] {
        assert_eq!(status(&Board::from_fen(fen).unwrap()), expected);
    }
    let b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 w").unwrap();
    assert!(
        legal_moves(&b)
            .iter()
            .filter(|&&m| status(&after(&b, m)) == Status::Checkmate)
            .count()
            > 1
    );
    assert!(unique_line(&b, 1).is_none());
}
// Independent bounded minimax oracle: attackers need one winning continuation,
// defenders must lose on every legal reply. Check the root alternatives too.
fn forced(b: &Board, attacker: Color, plies: u8) -> bool {
    if plies == 0 {
        return b.side_to_move != attacker
            && in_check(b, b.side_to_move)
            && legal_moves(b).is_empty();
    }
    let moves = legal_moves(b);
    if moves.is_empty() {
        return b.side_to_move != attacker && in_check(b, b.side_to_move);
    }
    let mut children = moves
        .into_iter()
        .map(|m| forced(&after(b, m), attacker, plies - 1));
    if b.side_to_move == attacker {
        children.any(|win| win)
    } else {
        children.all(|win| win)
    }
}
#[test]
fn sample_positions_have_one_exact_solution() {
    for (i, sample) in [
        include_str!("../samples/mate-1.txt"),
        include_str!("../samples/mate-2.txt"),
        include_str!("../samples/mate-3.txt"),
    ]
    .into_iter()
    .enumerate()
    {
        let field = |prefix: &str| sample.lines().find_map(|s| s.strip_prefix(prefix)).unwrap();
        let mut b = Board::from_fen(field("FEN: ")).unwrap();
        let depth = (i + 1) as u8;
        let line = unique_line(&b, depth).unwrap();
        let wins: Vec<_> = legal_moves(&b)
            .into_iter()
            .filter(|&m| forced(&after(&b, m), b.side_to_move, depth * 2 - 2))
            .collect();
        assert_eq!(wins, [line[0]]);
        if depth > 1 {
            assert!(!forced(&b, b.side_to_move, depth * 2 - 3));
        }
        assert_eq!(
            line.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" "),
            field("Solution: ")
        );
        for m in line {
            assert!(legal_moves(&b).contains(&m));
            b = after(&b, m);
        }
        assert_eq!(status(&b), Status::Checkmate);
    }
}
