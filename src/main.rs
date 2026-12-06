use macroquad::prelude::*;
mod settings;
use settings::{HEIGHT, WIDTH, window_conf};

#[derive(PartialEq)]
enum Side {
    White,
    Black,
}
#[derive(PartialEq)]
enum Piece {
    None,
    BlackPawn,
    BlackRook,
    BlackKnight,
    BlackBishop,
    BlackQueen,
    BlackKing,
    WhitePawn,
    WhiteRook,
    WhiteKnight,
    WhiteBishop,
    WhiteQueen,
    WhiteKing,
}
enum Case {
    Menu,
    Play,
    Retry,
}

struct Game {
    board: [[Piece; 8]; 8],
    turn: Side,
    selected: Option<(usize, usize)>,
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut case = Case::Menu;
    let mut side = Side::Black;
    let sprites = load_texture("assets/Chess_Pieces_Sprite.png")
        .await
        .unwrap();
    let mut game = Game {
        board: [
            [
                Piece::BlackRook,
                Piece::BlackKnight,
                Piece::BlackBishop,
                Piece::BlackQueen,
                Piece::BlackKing,
                Piece::BlackBishop,
                Piece::BlackKnight,
                Piece::BlackRook,
            ],
            [
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
                Piece::BlackPawn,
            ],
            [
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
            ],
            [
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
            ],
            [
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
            ],
            [
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
                Piece::None,
            ],
            [
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
                Piece::WhitePawn,
            ],
            [
                Piece::WhiteRook,
                Piece::WhiteKnight,
                Piece::WhiteBishop,
                Piece::WhiteQueen,
                Piece::WhiteKing,
                Piece::WhiteBishop,
                Piece::WhiteKnight,
                Piece::WhiteRook,
            ],
        ],
        turn: Side::White,
        selected: None,
    };
    loop {
        clear_background(WHITE);

        match case {
            Case::Menu => {
                menu(&mut side, &mut case);
            }
            Case::Play => {
                draw_board(&side);
                draw_pieces(&game, &side, &sprites);
                if is_mouse_button_down(MouseButton::Left) {
                    let mouse_position = mouse_position();
                    if game.board[(mouse_position.1 / 64.) as usize]
                        [(mouse_position.0 / 64.) as usize]
                        != Piece::None
                    {
                        game.selected = Some((
                            (mouse_position.0 / 64.) as usize,
                            (mouse_position.1 / 64.) as usize,
                        ));
                    }
                    println!("{:#?}", game.selected);
                }
            }
            Case::Retry => {}
        }

        next_frame().await;
    }
}

fn draw_pieces(game: &Game, side: &Side, sprites: &Texture2D) {
    for row in 0..8 {
        for col in 0..8 {
            let (src_x, src_y) = match game.board[row][col] {
                Piece::BlackKing => (0., 64.),
                Piece::BlackQueen => (64., 64.),
                Piece::BlackBishop => (128., 64.),
                Piece::BlackKnight => (192., 64.),
                Piece::BlackRook => (256., 64.),
                Piece::BlackPawn => (320., 64.),
                Piece::WhiteKing => (0., 0.),
                Piece::WhiteQueen => (64., 0.),
                Piece::WhiteBishop => (128., 0.),
                Piece::WhiteKnight => (192., 0.),
                Piece::WhiteRook => (256., 0.),
                Piece::WhitePawn => (320., 0.),
                Piece::None => continue,
            };

            let (dc, dr) = if *side == Side::White {
                (col, row)
            } else {
                (7 - col, 7 - row)
            };
            let params = DrawTextureParams {
                source: Some(Rect::new(src_x, src_y, 64., 64.)),
                ..Default::default()
            };
            draw_texture_ex(sprites, dc as f32 * 64., dr as f32 * 64., WHITE, params);
        }
    }
}
fn menu(side: &mut Side, case: &mut Case) {
    let title = "PLAY AS";
    let w = measure_text(title, None, 64, 1.).width;
    draw_text(
        title,
        (WIDTH as f32 - w) / 2.,
        HEIGHT as f32 / 3.,
        64.,
        BLACK,
    );

    let (mx, my) = mouse_position();
    for (label, target_side, x_ratio) in
        [("WHITE", Side::White, 0.25), ("BLACK", Side::Black, 0.75)]
    {
        let dim = measure_text(label, None, 32, 1.);
        let x = WIDTH as f32 * x_ratio - dim.width / 2.;
        let y = HEIGHT as f32 / 2.;
        let hovered = Rect::new(x, y - dim.offset_y, dim.width, dim.height).contains(vec2(mx, my));

        draw_text(label, x, y, 32., if hovered { GREEN } else { BLACK });
        if hovered && is_mouse_button_down(MouseButton::Left) {
            *side = target_side;
            *case = Case::Play;
        }
    }
}
fn draw_board(side: &Side) {
    for x in 0..8 {
        for y in 0..8 {
            let color = if (x + y) % 2 == 0 {
                WHITE
            } else {
                Color::new(0., 0., 0., 0.5)
            };
            draw_rectangle(x as f32 * 64., y as f32 * 64., 64., 64., color);
        }
    }

    let (files, ranks) = if *side == Side::White {
        ("abcdefgh", "87654321")
    } else {
        ("hgfedcba", "12345678")
    };
    for i in 0..8 {
        let offset = i as f32 * 64.;
        draw_text(&files[i..=i], 54. + offset, 508., 16., GOLD);
        draw_text(&ranks[i..=i], 2., 14. + offset, 16., GOLD);
    }
}
