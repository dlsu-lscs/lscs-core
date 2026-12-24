package member

import (
	"github.com/dlsu-lscs/lscs-core-api/internal/auth"
	"github.com/dlsu-lscs/lscs-core-api/internal/database"
	"github.com/dlsu-lscs/lscs-core-api/internal/storage"
)

type Handler struct {
	dbService   database.Service
	s3Service   *storage.S3Service
	rbacService *auth.RBACService
}

func NewHandler(dbService database.Service, s3Service *storage.S3Service, rbacService *auth.RBACService) *Handler {
	return &Handler{
		dbService:   dbService,
		s3Service:   s3Service,
		rbacService: rbacService,
	}
}
