//! The wire: a message as bytes, and back.

use polaroid_core::{Fault, FrameId, Stage, State};
use polaroid_work::{
    Answer,
    Ask,
    Check,
    Extent,
    Found,
    Message,
    Picture,
    Rows,
    Want,
    receive,
    send,
};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, document};

/// Returns `message` as the bytes it is sent as.
fn sent(mut message: impl Message) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    send(&mut bytes, &mut message)?;
    Ok(bytes)
}

/// Returns the frame of the node `n1`.
fn frame() -> Result<FrameId> {
    Ok(FrameId::try_from("n1/frame".to_owned())?)
}

/// Returns a page of rows as an answer.
fn page() -> Result<Answer> {
    let rows = df!("n" => [1, 2, 3], "name" => [Some("a"), None, Some("c")])?;
    Ok(Answer::Rows(Rows {
        revision: 7,
        frame: frame()?,
        from: 40,
        rows,
    }))
}

#[test]
fn a_question_crosses_the_wire_as_it_was_asked_with_the_file_it_holds() -> Result {
    let file = document(json!({ "nodes": [{ "id": "n1", "block": "table" }] }))?;
    let asks = [
        Ask::Open {
            file: Some("/work/pipeline.json".into()),
            allow: vec!["utils".to_owned()],
        },
        Ask::Check {
            revision: 3,
            document: file.clone(),
        },
        Ask::Collect {
            revision: 3,
            document: file,
            frames: vec![Want {
                frame: frame()?,
                without: vec!["picture".to_owned()],
            }],
            facts: Vec::new(),
            writers: Vec::new(),
            is_handed_over: false,
        },
        Ask::Copy {
            frame: frame()?,
            rows: 2..9,
            columns: vec!["n".to_owned()],
        },
        Ask::Picture {
            frame: frame()?,
            column: "plot".to_owned(),
            row: 0,
            view: Some(Extent {
                x: Some((0.0, 1.5)),
                y: None,
            }),
            size: Some([640, 480]),
        },
    ];
    for ask in asks {
        let bytes = sent(ask.clone())?;
        assert_eq!(receive::<Ask>(&mut bytes.as_slice())?, Some(ask));
    }
    Ok(())
}

#[test]
fn an_answer_is_plain_data_and_a_check_crosses_with_each_node_s_state() -> Result {
    let fault = Fault {
        node: Some("n2".into()),
        at: Some("/n".into()),
        row: None,
        stage: Stage::Args,
        why: "a number is wanted".to_owned(),
    };
    let found = |state: State| Found {
        block: "limit".to_owned(),
        inputs: vec![None],
        is_enabled: true,
        writes: false,
        state,
        outputs: [
            (
                "frame".to_owned(),
                Ok(Schema::from_iter([Field::new(
                    "n".into(),
                    DataType::Int64,
                )])),
            ),
            ("rest".to_owned(), Err(fault.clone())),
        ]
        .into(),
    };
    let check = Check {
        revision: 3,
        file: Vec::new(),
        nodes: [
            ("n1".into(), found(State::Sound)),
            ("n2".into(), found(State::Faulty(fault.clone()))),
        ]
        .into(),
        writers: Err(fault),
        holes: Default::default(),
        functions: Default::default(),
    };
    let answers = [
        Answer::Checked(check),
        Answer::Copied("1\t2".to_owned()),
        Answer::Refused("no file is open".to_owned()),
    ];
    for answer in answers {
        let bytes = sent(answer.clone())?;
        assert_eq!(receive::<Answer>(&mut bytes.as_slice())?, Some(answer));
    }
    Ok(())
}

#[test]
fn rows_travel_beside_their_answer_as_arrow_and_arrive_as_they_were() -> Result {
    let bytes = sent(page()?)?;
    let Some(Answer::Rows(rows)) = receive::<Answer>(&mut bytes.as_slice())? else {
        return Err("the answer is a page of rows".into());
    };
    assert_eq!((rows.revision, rows.from), (7, 40));
    assert!(
        rows.rows
            .equals_missing(&df!("n" => [1, 2, 3], "name" => [Some("a"), None, Some("c")])?)
    );
    // the head is JSON without the rows, which follow it as their own part
    let head = usize::try_from(u64::from_le_bytes(bytes[8..16].try_into()?))?;
    let text = std::str::from_utf8(&bytes[16..16 + head])?;
    assert_eq!(
        text,
        r#"{"Rows":{"revision":7,"frame":"n1/frame","from":40}}"#
    );
    assert!(bytes.len() > 16 + head + 8);
    Ok(())
}

#[test]
fn a_column_of_categories_crosses_the_wire_whatever_chunks_it_lies_in() -> Result {
    let kinds = DataType::from_categories(Categories::global());
    let chunk = |names: [&str; 2]| {
        DataFrame::new_infer_height(vec![Column::new("kind".into(), names).cast(&kinds)?])
    };
    // each chunk uses categories of its own, as the chunks of a frame that was collected do
    let mut rows = chunk(["a", "b"])?;
    rows.vstack_mut(&chunk(["c", "a"])?)?;
    let bytes = sent(Answer::Rows(Rows {
        revision: 7,
        frame: frame()?,
        from: 0,
        rows: rows.clone(),
    }))?;
    let Some(Answer::Rows(page)) = receive::<Answer>(&mut bytes.as_slice())? else {
        return Err("the answer is a page of rows".into());
    };
    assert_eq!(page.rows.dtypes(), [kinds]);
    assert!(
        page.rows
            .equals_missing(&rows)
    );
    Ok(())
}

#[test]
fn the_bytes_of_a_picture_travel_beside_their_answer_as_they_are() -> Result {
    let picture = |bytes| {
        Ok::<_, Box<dyn std::error::Error>>(Answer::Picture(Picture {
            revision: 7,
            frame: frame()?,
            row: 2,
            view: None,
            size: None,
            bytes,
            hover: None,
        }))
    };
    let (mut drawn, mut wire) = (picture(Ok(vec![0, 255, 7]))?, Vec::new());
    send(&mut wire, &mut drawn)?;
    // the head says no byte, the three follow it after their length, and what was sent is whole
    let head = usize::try_from(u64::from_le_bytes(wire[8..16].try_into()?))?;
    assert!(std::str::from_utf8(&wire[16..16 + head])?.contains(r#""bytes":{"Ok":[]}"#));
    assert_eq!(
        wire[16 + head..],
        [
            3, 0, 0, 0, 0, 0, 0, 0, 0, 255, 7
        ]
    );
    assert_eq!(drawn, picture(Ok(vec![0, 255, 7]))?);
    assert_eq!(receive::<Answer>(&mut wire.as_slice())?, Some(drawn));
    let refused = picture(Err("no rows".to_owned()))?;
    let wire = sent(refused.clone())?;
    assert_eq!(receive::<Answer>(&mut wire.as_slice())?, Some(refused));
    Ok(())
}

#[test]
fn messages_follow_one_another_and_a_stream_that_ends_between_two_ends_them() -> Result {
    let open = Ask::Open {
        file: None,
        allow: Vec::new(),
    };
    let mut stream = sent(open.clone())?;
    stream.extend(sent(Ask::Rows {
        frame: frame()?,
        from: 0,
        len: 50,
    })?);
    let mut rest = stream.as_slice();
    assert_eq!(receive::<Ask>(&mut rest)?, Some(open));
    assert!(matches!(
        receive::<Ask>(&mut rest)?,
        Some(Ask::Rows { len: 50, .. })
    ));
    assert_eq!(receive::<Ask>(&mut rest)?, None);
    Ok(())
}

#[test]
fn a_message_cut_short_and_rows_where_none_belong_are_refused_with_what_is_wrong() -> Result {
    let whole = sent(page()?)?;
    let cut = &whole[..whole.len() - 5];
    let why = receive::<Answer>(&mut &*cut)
        .err()
        .ok_or("a cut message is refused")?;
    let length = whole.len() - 8;
    assert_eq!(
        why,
        format!(
            "a message of {length} bytes ended after {} bytes",
            length - 5
        )
    );
    // a question carries nothing, and a page of rows does not come without them
    let mut stray = sent(Ask::Open {
        file: None,
        allow: Vec::new(),
    })?;
    let longer = (stray.len() as u64).to_le_bytes();
    stray[..8].copy_from_slice(&longer);
    stray.extend(0u64.to_le_bytes());
    let why = receive::<Ask>(&mut stray.as_slice()).err();
    assert_eq!(
        why.as_deref(),
        Some("more came with a message than it carries")
    );
    let head = br#"{"Rows":{"revision":7,"frame":"n1/frame","from":40}}"#;
    let mut bare = ((head.len() + 8) as u64)
        .to_le_bytes()
        .to_vec();
    bare.extend((head.len() as u64).to_le_bytes());
    bare.extend(head);
    let why = receive::<Answer>(&mut bare.as_slice()).err();
    assert_eq!(
        why.as_deref(),
        Some("a message that carries rows came without them")
    );
    let why = receive::<Ask>(&mut &b"\x09\0\0\0\0\0\0\0\x04\0\0\0\0\0\0\0{"[..]).err();
    assert_eq!(
        why.as_deref(),
        Some("a message ends inside one of its parts")
    );
    Ok(())
}

#[test]
fn a_number_crosses_the_wire_to_its_last_bit() -> Result {
    // parts of an axis as a wheel makes them, which a window compares with what comes back
    let mut part = (0.0, 1.0);
    for turn in 0..200 {
        let under = part.0 + 0.4857 * (part.1 - part.0);
        let by = if turn % 3 == 0 { 1.0 / 0.85 } else { 0.85 };
        part = (under - (under - part.0) * by, under + (part.1 - under) * by);
        let ask = Ask::Picture {
            frame: frame()?,
            column: "plot".to_owned(),
            row: 0,
            view: Some(Extent {
                x: Some(part),
                y: None,
            }),
            size: Some([640, 480]),
        };
        let bytes = sent(ask.clone())?;
        assert_eq!(receive::<Ask>(&mut bytes.as_slice())?, Some(ask));
    }
    Ok(())
}
