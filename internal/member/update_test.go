package member

import (
	"database/sql/driver"
	"net/http"
	"net/http/httptest"
	"strconv"
	"strings"
	"testing"

	"github.com/DATA-DOG/go-sqlmock"
	"github.com/labstack/echo/v4"
	"github.com/stretchr/testify/assert"

	"github.com/dlsu-lscs/lscs-core-api/internal/auth"
	"github.com/dlsu-lscs/lscs-core-api/internal/helpers"
)

const (
	actorID  = 1
	targetID = 2
)

func placedMemberRow(id int, position, committee string) *sqlmock.Rows {
	return sqlmock.NewRows([]string{
		"id", "email", "full_name", "nickname", "image_url",
		"committee_id", "committee_name", "division_id", "division_name",
		"position_id", "position_name", "house_name",
		"contact_number", "college", "program",
		"interests", "discord", "fb_link", "telegram",
	}).AddRow(
		id, "member@dlsu.edu.ph", "Test Member", nil, nil,
		committee, nil, nil, nil,
		position, nil, nil,
		nil, nil, nil,
		nil, nil, nil, nil,
	)
}

func TestUpdateMemberByIDHandler(t *testing.T) {
	tests := []struct {
		name            string
		admin           bool
		actorPosition   string
		actorCommittee  string
		target          int
		targetPosition  string
		targetCommittee string
		body            string
		wantStatus      int
	}{
		{"member cannot promote themselves", false, "MEM", "RND", actorID, "MEM", "RND", `{"position_id":"PRES"}`, http.StatusForbidden},
		{"member cannot change their own committee", false, "MEM", "HRD", actorID, "MEM", "HRD", `{"committee_id":"RND"}`, http.StatusForbidden},
		{"one denied field rejects the whole update", false, "MEM", "RND", actorID, "MEM", "RND", `{"nickname":"x","email":"x@dlsu.edu.ph"}`, http.StatusForbidden},
		{"member can edit their own contact details", false, "MEM", "RND", actorID, "MEM", "RND", `{"nickname":"x","image_url":"y"}`, http.StatusOK},
		{"member cannot edit someone else", false, "MEM", "RND", targetID, "MEM", "RND", `{"nickname":"x"}`, http.StatusForbidden},
		{"admin can change their own position", true, "MEM", "RND", actorID, "MEM", "RND", `{"position_id":"PRES"}`, http.StatusOK},
		{"VP can promote below their own level", false, "VP", "RND", targetID, "MEM", "RND", `{"position_id":"AVP"}`, http.StatusOK},
		{"VP cannot promote to their own level", false, "VP", "RND", targetID, "MEM", "RND", `{"position_id":"VP"}`, http.StatusForbidden},
		{"VP cannot promote above their own level", false, "VP", "RND", targetID, "MEM", "RND", `{"position_id":"PRES"}`, http.StatusForbidden},
		{"lowercase position does not bypass the check", false, "VP", "RND", targetID, "MEM", "RND", `{"position_id":"pres"}`, http.StatusForbidden},
		{"VP cannot move members to another committee", false, "VP", "HRD", targetID, "MEM", "HRD", `{"committee_id":"RND"}`, http.StatusForbidden},
		{"EVP can move members to another committee", false, "EVP", "EXE", targetID, "MEM", "HRD", `{"committee_id":"RND"}`, http.StatusOK},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			db, mock, err := sqlmock.New()
			assert.NoError(t, err)
			defer db.Close()

			// the number of permission lookups isn't what's being tested
			mock.MatchExpectationsInOrder(false)
			for range 4 {
				mock.ExpectQuery("SELECT EXISTS").WithArgs(actorID).
					WillReturnRows(sqlmock.NewRows([]string{"exists"}).AddRow(tt.admin))
				mock.ExpectQuery("SELECT (.+) FROM members m").WithArgs(actorID).
					WillReturnRows(placedMemberRow(actorID, tt.actorPosition, tt.actorCommittee))
				mock.ExpectQuery("SELECT (.+) FROM members m").WithArgs(targetID).
					WillReturnRows(placedMemberRow(targetID, tt.targetPosition, tt.targetCommittee))
			}
			if tt.wantStatus == http.StatusOK {
				mock.ExpectExec("UPDATE members SET").WillReturnResult(sqlmock.NewResult(0, 1))
			}

			dbService := &mockDBService{db: db}
			h := NewHandler(dbService, nil, auth.NewRBACService(dbService))
			c, rec := updateContext(tt.body)
			c.Set("user_id", int32(actorID))
			c.SetParamNames("id")
			c.SetParamValues(strconv.Itoa(tt.target))

			// without an expected UPDATE, running one would return a 500 from the handler
			assert.NoError(t, h.UpdateMemberByIDHandler(c))
			assert.Equal(t, tt.wantStatus, rec.Code, rec.Body.String())
		})
	}
}

func TestUpdatesSendNullForOmittedFields(t *testing.T) {
	t.Run("by id", func(t *testing.T) {
		db, mock, err := sqlmock.New()
		assert.NoError(t, err)
		defer db.Close()

		mock.ExpectQuery("SELECT (.+) FROM members m").WillReturnRows(placedMemberRow(actorID, "MEM", "RND"))
		mock.ExpectQuery("SELECT EXISTS").WillReturnRows(sqlmock.NewRows([]string{"exists"}).AddRow(false))
		args := make([]driver.Value, 15)
		args[1], args[14] = "x", actorID
		mock.ExpectExec("position_id = COALESCE").WithArgs(args...).WillReturnResult(sqlmock.NewResult(0, 1))
		mock.ExpectQuery("SELECT (.+) FROM members m").WillReturnRows(placedMemberRow(actorID, "MEM", "RND"))

		dbService := &mockDBService{db: db}
		h := NewHandler(dbService, nil, auth.NewRBACService(dbService))
		c, rec := updateContext(`{"nickname":"x"}`)
		c.Set("user_id", int32(actorID))
		c.SetParamNames("id")
		c.SetParamValues(strconv.Itoa(actorID))

		assert.NoError(t, h.UpdateMemberByIDHandler(c))
		assert.Equal(t, http.StatusOK, rec.Code)
		assert.NoError(t, mock.ExpectationsWereMet())
	})

	t.Run("self", func(t *testing.T) {
		db, mock, err := sqlmock.New()
		assert.NoError(t, err)
		defer db.Close()

		mock.ExpectQuery("SELECT (.+) FROM members m").WillReturnRows(placedMemberRow(actorID, "MEM", "RND"))
		mock.ExpectExec("telegram = COALESCE").WithArgs("x", nil, nil, nil, nil, nil, nil, actorID).
			WillReturnResult(sqlmock.NewResult(0, 1))
		mock.ExpectQuery("SELECT (.+) FROM members m").WillReturnRows(placedMemberRow(actorID, "MEM", "RND"))

		h := NewHandler(&mockDBService{db: db}, nil, nil)
		c, rec := updateContext(`{"nickname":"x"}`)
		c.Set("user_email", "member@dlsu.edu.ph")

		assert.NoError(t, h.UpdateMeHandler(c))
		assert.Equal(t, http.StatusOK, rec.Code)
		assert.NoError(t, mock.ExpectationsWereMet())
	})
}

func TestInvalidUpdateIsNotSaved(t *testing.T) {
	for name, body := range map[string]string{
		"fails validation": `{"telegram":"` + strings.Repeat("x", 101) + `"}`,
		"malformed json":   `{"telegram":`,
	} {
		t.Run(name, func(t *testing.T) {
			db, mock, err := sqlmock.New()
			assert.NoError(t, err)
			defer db.Close()

			// no UPDATE is expected
			mock.ExpectQuery("SELECT (.+) FROM members m").WillReturnRows(placedMemberRow(actorID, "MEM", "RND"))

			h := NewHandler(&mockDBService{db: db}, nil, nil)
			c, rec := updateContext(body)
			c.Set("user_email", "member@dlsu.edu.ph")

			assert.ErrorIs(t, h.UpdateMeHandler(c), helpers.ErrResponseSent)
			assert.Equal(t, http.StatusBadRequest, rec.Code)
			assert.NoError(t, mock.ExpectationsWereMet())
		})
	}
}

func updateContext(body string) (echo.Context, *httptest.ResponseRecorder) {
	req := httptest.NewRequest(http.MethodPut, "/", strings.NewReader(body))
	req.Header.Set(echo.HeaderContentType, echo.MIMEApplicationJSON)
	rec := httptest.NewRecorder()
	return echo.New().NewContext(req, rec), rec
}
